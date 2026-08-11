use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;

use chrono::Utc;
use tauri::{AppHandle, Emitter};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::config::ConfigStore;
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::{DownloadTask, ResourceItem, ResourceKind, TaskStatus};
use crate::telegram::TelegramService;

#[derive(Default)]
pub struct DownloadManager {
    tasks: Arc<RwLock<HashMap<String, DownloadTask>>>,
    cancelled: Arc<RwLock<HashSet<String>>>,
}

pub struct StartDownload {
    pub app: AppHandle,
    pub db: Database,
    pub config: Arc<ConfigStore>,
    pub telegram: Arc<TelegramService>,
    pub group_id: i64,
    pub group_title: String,
    pub resource_ids: Vec<String>,
}

struct DownloadRun<'a> {
    app: &'a AppHandle,
    tasks: &'a RwLock<HashMap<String, DownloadTask>>,
    cancelled: &'a RwLock<HashSet<String>>,
    task_id: &'a str,
    db: &'a Database,
    telegram: &'a TelegramService,
    group_dir: &'a Path,
}

impl DownloadManager {
    pub async fn tasks(&self) -> Vec<DownloadTask> {
        let mut tasks = self
            .tasks
            .read()
            .await
            .values()
            .cloned()
            .collect::<Vec<_>>();
        tasks.sort_by_key(|task| std::cmp::Reverse(task.created_at));
        tasks
    }

    pub async fn cancel(&self, task_id: &str) {
        self.cancelled.write().await.insert(task_id.to_owned());
    }

    pub async fn start(&self, request: StartDownload) -> AppResult<DownloadTask> {
        let resources = request
            .db
            .selected_resources(request.group_id, &request.resource_ids)
            .await?;
        if resources.is_empty() {
            return Err(AppError::Configuration(
                "所选资源不存在，请重新同步群组后再试".into(),
            ));
        }
        let task = DownloadTask {
            id: Uuid::new_v4().to_string(),
            group_id: request.group_id,
            title: format!("归档 {}", request.group_title),
            status: TaskStatus::Queued,
            completed: 0,
            total: resources.len(),
            skipped: 0,
            current_file: None,
            error: None,
            created_at: Utc::now(),
        };
        self.tasks
            .write()
            .await
            .insert(task.id.clone(), task.clone());

        let tasks = Arc::clone(&self.tasks);
        let cancelled = Arc::clone(&self.cancelled);
        let task_id = task.id.clone();
        tauri::async_runtime::spawn(async move {
            update_task(&request.app, &tasks, &task_id, |task| {
                task.status = TaskStatus::Running
            })
            .await;
            let settings = request.config.get().await;
            let group_dir = settings
                .output_dir
                .join(sanitize_filename::sanitize(&request.group_title));
            let run = DownloadRun {
                app: &request.app,
                tasks: &tasks,
                cancelled: &cancelled,
                task_id: &task_id,
                db: &request.db,
                telegram: &request.telegram,
                group_dir: &group_dir,
            };
            let result = run_downloads(run, resources).await;
            match result {
                Ok(false) => {
                    update_task(&request.app, &tasks, &task_id, |task| {
                        task.status = TaskStatus::Completed;
                        task.current_file = None;
                    })
                    .await;
                }
                Ok(true) => {
                    update_task(&request.app, &tasks, &task_id, |task| {
                        task.status = TaskStatus::Cancelled;
                        task.current_file = None;
                    })
                    .await;
                }
                Err(error) => {
                    update_task(&request.app, &tasks, &task_id, |task| {
                        task.status = TaskStatus::Failed;
                        task.error = Some(error.to_string());
                    })
                    .await;
                }
            }
            cancelled.write().await.remove(&task_id);
        });
        Ok(task)
    }
}

async fn run_downloads(run: DownloadRun<'_>, resources: Vec<ResourceItem>) -> AppResult<bool> {
    for resource in resources {
        if run.cancelled.read().await.contains(run.task_id) {
            return Ok(true);
        }
        let kind = ResourceKind::from_str(&resource.kind).map_err(AppError::Configuration)?;
        let directory = run.group_dir.join(kind.subdir());
        tokio::fs::create_dir_all(&directory).await?;
        let path = resource_path(&directory, &resource, kind);
        let display_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("resource")
            .to_owned();

        if let Some(existing_path) = cached_download_path(run.db, &resource, &path).await? {
            let cached_name = existing_path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or(&display_name)
                .to_owned();
            update_task(run.app, run.tasks, run.task_id, |task| {
                task.current_file = Some(format!("{cached_name}（已存在）"));
                task.completed += 1;
                task.skipped += 1;
            })
            .await;
            continue;
        }

        update_task(run.app, run.tasks, run.task_id, |task| {
            task.current_file = Some(display_name);
        })
        .await;

        match kind {
            ResourceKind::Text => {
                let body = format!(
                    "# Telegram 消息 {}\n\n{}\n",
                    resource.message_id, resource.text
                );
                tokio::fs::write(&path, body).await?;
            }
            ResourceKind::Link => tokio::fs::write(&path, &resource.text).await?,
            ResourceKind::Poll => {
                let json = serde_json::json!({
                    "message_id": resource.message_id,
                    "caption": resource.text,
                    "note": "Poll snapshot details require a future Telegram raw API extension."
                });
                tokio::fs::write(&path, serde_json::to_vec_pretty(&json)?).await?;
            }
            _ => {
                run.telegram
                    .download_media(resource.group_id, resource.message_id, &path)
                    .await?;
            }
        }
        run.db.set_local_path(&resource.id, &path).await?;
        update_task(run.app, run.tasks, run.task_id, |task| task.completed += 1).await;
    }
    Ok(false)
}

async fn cached_download_path(
    db: &Database,
    resource: &ResourceItem,
    destination: &Path,
) -> AppResult<Option<PathBuf>> {
    if let Some(cached) = resource.local_path.as_deref() {
        let cached = PathBuf::from(cached);
        if is_file(&cached).await? {
            return Ok(Some(cached));
        }
        db.clear_local_path(&resource.id).await?;
    }

    if is_file(destination).await? {
        db.set_local_path(&resource.id, destination).await?;
        return Ok(Some(destination.to_path_buf()));
    }

    Ok(None)
}

async fn is_file(path: &Path) -> AppResult<bool> {
    match tokio::fs::metadata(path).await {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn resource_path(directory: &Path, resource: &ResourceItem, kind: ResourceKind) -> PathBuf {
    let extension = match kind {
        ResourceKind::Text => "md".to_owned(),
        ResourceKind::Link => "txt".to_owned(),
        ResourceKind::Poll => "json".to_owned(),
        _ => resource
            .file_name
            .as_deref()
            .and_then(|name| Path::new(name).extension())
            .and_then(|extension| extension.to_str())
            .map(ToOwned::to_owned)
            .or_else(|| {
                resource
                    .mime_type
                    .as_deref()
                    .and_then(mime_guess::get_mime_extensions_str)
                    .and_then(|values| values.first().copied())
                    .map(ToOwned::to_owned)
            })
            .unwrap_or_else(|| "bin".into()),
    };
    let base = resource
        .file_name
        .as_deref()
        .map(sanitize_filename::sanitize)
        .filter(|name| !name.is_empty())
        .map(|name| format!("{}-{name}", resource.message_id))
        .unwrap_or_else(|| format!("message-{}.{}", resource.message_id, extension));
    directory.join(base)
}

async fn update_task(
    app: &AppHandle,
    tasks: &RwLock<HashMap<String, DownloadTask>>,
    task_id: &str,
    update: impl FnOnce(&mut DownloadTask),
) {
    let mut tasks = tasks.write().await;
    if let Some(task) = tasks.get_mut(task_id) {
        update(task);
        let _ = app.emit("download-progress", task.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::NewResource;

    async fn resource_fixture(db: &Database, id: &str) -> ResourceItem {
        db.upsert_group(1, "Test", None, "group", 0, None)
            .await
            .unwrap();
        db.upsert_message(1, 1, "hello", "2026-01-01T00:00:00Z")
            .await
            .unwrap();
        db.upsert_resource(&NewResource {
            id: id.into(),
            group_id: 1,
            message_id: 1,
            kind: ResourceKind::Text,
            text: "hello".into(),
            file_name: None,
            mime_type: None,
            size: None,
            created_at: "2026-01-01T00:00:00Z".into(),
        })
        .await
        .unwrap();
        db.list_resources(1, None).await.unwrap().remove(0)
    }

    #[tokio::test]
    async fn deduplicates_with_database_and_disk_state() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::connect(&dir.path().join("dedupe.db"))
            .await
            .unwrap();
        let destination = dir.path().join("messages").join("message-1.md");
        tokio::fs::create_dir_all(destination.parent().unwrap())
            .await
            .unwrap();

        let mut resource = resource_fixture(&db, "resource").await;
        let missing_cache = dir.path().join("missing.md");
        db.set_local_path(&resource.id, &missing_cache)
            .await
            .unwrap();
        resource.local_path = Some(missing_cache.to_string_lossy().into_owned());
        tokio::fs::write(&destination, "already downloaded")
            .await
            .unwrap();

        let existing = cached_download_path(&db, &resource, &destination)
            .await
            .unwrap();
        let refreshed = db.list_resources(1, None).await.unwrap().remove(0);

        assert_eq!(existing.as_deref(), Some(destination.as_path()));
        assert_eq!(
            refreshed.local_path.as_deref(),
            Some(destination.to_string_lossy().as_ref())
        );
    }

    #[tokio::test]
    async fn downloads_again_when_cache_and_file_are_missing() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::connect(&dir.path().join("missing.db"))
            .await
            .unwrap();
        let mut resource = resource_fixture(&db, "resource").await;
        let missing_cache = dir.path().join("cached.md");
        let destination = dir.path().join("destination.md");
        db.set_local_path(&resource.id, &missing_cache)
            .await
            .unwrap();
        resource.local_path = Some(missing_cache.to_string_lossy().into_owned());

        let existing = cached_download_path(&db, &resource, &destination)
            .await
            .unwrap();
        let refreshed = db.list_resources(1, None).await.unwrap().remove(0);

        assert!(existing.is_none());
        assert!(refreshed.local_path.is_none());
    }
}
