use std::str::FromStr;

use tauri::{AppHandle, State};

use crate::download::StartDownload;
use crate::error::{AppError, AppResult};
use crate::models::{
    AppSettings, AuthState, DashboardSnapshot, DownloadTask, ResourceItem, ResourceKind,
    SettingsInput, SyncResult,
};
use crate::state::AppState;

async fn snapshot(state: &AppState) -> AppResult<DashboardSnapshot> {
    Ok(DashboardSnapshot {
        settings: state.config.public().await,
        auth: state.telegram.auth_state().await,
        groups: state.db.groups().await?,
        tasks: state.downloads.tasks().await,
        resource_counts: state.db.resource_counts().await?,
        downloaded_counts: state.db.downloaded_counts().await?,
    })
}

#[tauri::command]
pub async fn get_dashboard_snapshot(state: State<'_, AppState>) -> AppResult<DashboardSnapshot> {
    snapshot(&state).await
}

#[tauri::command]
pub async fn save_settings(
    state: State<'_, AppState>,
    settings: SettingsInput,
) -> AppResult<AppSettings> {
    let settings = state.config.update(settings).await?;
    state.telegram.reset().await;
    state.telegram.initialize().await;
    Ok(settings)
}

#[tauri::command]
pub async fn request_login_code(state: State<'_, AppState>, phone: String) -> AppResult<AuthState> {
    state.telegram.request_login_code(phone).await
}

#[tauri::command]
pub async fn confirm_login(state: State<'_, AppState>, code: String) -> AppResult<AuthState> {
    state.telegram.confirm_login(code).await
}

#[tauri::command]
pub async fn confirm_password(
    state: State<'_, AppState>,
    password: String,
) -> AppResult<AuthState> {
    state.telegram.confirm_password(password).await
}

#[tauri::command]
pub async fn logout(state: State<'_, AppState>) -> AppResult<AuthState> {
    state.telegram.logout().await
}

#[tauri::command]
pub async fn refresh_groups(state: State<'_, AppState>) -> AppResult<DashboardSnapshot> {
    state.telegram.refresh_groups(&state.db).await?;
    snapshot(&state).await
}

#[tauri::command]
pub async fn sync_group(
    state: State<'_, AppState>,
    group_id: i64,
    limit: usize,
) -> AppResult<SyncResult> {
    state.telegram.sync_group(&state.db, group_id, limit).await
}

#[tauri::command]
pub async fn list_resources(
    state: State<'_, AppState>,
    group_id: i64,
    kind: Option<String>,
) -> AppResult<Vec<ResourceItem>> {
    let kind = kind
        .map(|value| ResourceKind::from_str(&value).map_err(AppError::Configuration))
        .transpose()?;
    state.db.list_resources(group_id, kind).await
}

#[tauri::command]
pub async fn list_downloaded_resources(
    state: State<'_, AppState>,
    kind: Option<String>,
) -> AppResult<Vec<ResourceItem>> {
    let kind = kind
        .map(|value| ResourceKind::from_str(&value).map_err(AppError::Configuration))
        .transpose()?;
    state.db.list_downloaded_resources(kind).await
}

#[tauri::command]
pub async fn start_download(
    app: AppHandle,
    state: State<'_, AppState>,
    group_id: i64,
    resource_ids: Vec<String>,
) -> AppResult<DownloadTask> {
    if resource_ids.is_empty() {
        return Err(AppError::Configuration("请至少选择一项资源".into()));
    }
    if resource_ids.len() > 5_000 {
        return Err(AppError::Configuration(
            "单次下载最多可选择 5000 项资源".into(),
        ));
    }
    let group = state
        .db
        .groups()
        .await?
        .into_iter()
        .find(|group| group.id == group_id)
        .ok_or(AppError::GroupNotFound(group_id))?;
    state
        .downloads
        .start(StartDownload {
            app,
            db: state.db.clone(),
            config: state.config.clone(),
            telegram: state.telegram.clone(),
            group_id,
            group_title: group.title,
            resource_ids,
        })
        .await
}

#[tauri::command]
pub async fn cancel_download(state: State<'_, AppState>, task_id: String) -> AppResult<()> {
    state.downloads.cancel(&task_id).await;
    Ok(())
}
