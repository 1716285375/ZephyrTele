use std::sync::Arc;

use tauri::Manager;

use crate::commands;
use crate::config::ConfigStore;
use crate::db::Database;
use crate::download::DownloadManager;
use crate::error::{AppError, AppResult};
use crate::telegram::TelegramService;

pub struct AppState {
    pub config: Arc<ConfigStore>,
    pub db: Database,
    pub telegram: Arc<TelegramService>,
    pub downloads: DownloadManager,
}

impl AppState {
    async fn initialize(app_data_dir: std::path::PathBuf) -> AppResult<Self> {
        tokio::fs::create_dir_all(&app_data_dir).await?;
        let config = Arc::new(ConfigStore::load(&app_data_dir).await?);
        let db = Database::connect(&app_data_dir.join("zephyr-tele.db")).await?;
        let telegram = Arc::new(TelegramService::new(
            Arc::clone(&config),
            app_data_dir.join("telegram.session"),
        ));
        Ok(Self {
            config,
            db,
            telegram,
            downloads: DownloadManager::default(),
        })
    }
}

pub fn build_app() -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default()
        .setup(|app| {
            let _ = dotenvy::dotenv();
            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| AppError::Configuration(error.to_string()))?;
            let state = tauri::async_runtime::block_on(AppState::initialize(app_data_dir))?;
            let telegram = Arc::clone(&state.telegram);
            app.manage(state);
            tauri::async_runtime::spawn(async move {
                telegram.initialize().await;
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_dashboard_snapshot,
            commands::save_settings,
            commands::request_login_code,
            commands::confirm_login,
            commands::confirm_password,
            commands::logout,
            commands::refresh_groups,
            commands::sync_group,
            commands::list_resources,
            commands::list_downloaded_resources,
            commands::start_download,
            commands::cancel_download,
        ])
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tempfile::tempdir;

    use super::AppState;
    use crate::config::RuntimeSettings;

    #[tokio::test]
    async fn local_initialization_does_not_wait_for_telegram() {
        let directory = tempdir().expect("temporary app data directory");
        let settings = RuntimeSettings {
            api_id: Some(1),
            api_hash: Some("test-api-hash".to_owned()),
            proxy_url: None,
            output_dir: directory.path().join("downloads"),
            concurrent_downloads: 3,
            message_batch_size: 100,
            skip_large_video_mb: 100,
        };
        tokio::fs::write(
            directory.path().join("settings.json"),
            serde_json::to_vec(&settings).expect("serialize settings"),
        )
        .await
        .expect("write settings");

        let result = tokio::time::timeout(
            Duration::from_secs(1),
            AppState::initialize(directory.path().to_path_buf()),
        )
        .await;

        result
            .expect("local app initialization waited for Telegram network access")
            .expect("initialize local app state");
    }
}
