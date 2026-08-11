use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::error::{AppError, AppResult};
use crate::models::{AppSettings, SettingsInput};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeSettings {
    pub api_id: Option<i32>,
    pub api_hash: Option<String>,
    #[serde(default)]
    pub proxy_url: Option<String>,
    pub output_dir: PathBuf,
    pub concurrent_downloads: usize,
    pub message_batch_size: usize,
    pub skip_large_video_mb: u64,
}

impl RuntimeSettings {
    fn public(&self) -> AppSettings {
        AppSettings {
            api_id: self.api_id,
            api_hash_set: self.api_hash.as_ref().is_some_and(|hash| !hash.is_empty()),
            proxy_url: self.proxy_url.clone(),
            output_dir: self.output_dir.to_string_lossy().into_owned(),
            concurrent_downloads: self.concurrent_downloads,
            message_batch_size: self.message_batch_size,
            skip_large_video_mb: self.skip_large_video_mb,
        }
    }

    pub fn telegram_credentials(&self) -> AppResult<(i32, String)> {
        let api_id = self
            .api_id
            .ok_or_else(|| AppError::Configuration("请先在设置中填写 Telegram API ID".into()))?;
        let api_hash = self
            .api_hash
            .clone()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| AppError::Configuration("请先填写 Telegram API Hash".into()))?;
        Ok((api_id, api_hash))
    }
}

pub struct ConfigStore {
    path: PathBuf,
    value: RwLock<RuntimeSettings>,
}

impl ConfigStore {
    pub async fn load(app_data_dir: &Path) -> AppResult<Self> {
        tokio::fs::create_dir_all(app_data_dir).await?;
        let path = app_data_dir.join("settings.json");
        let default_output = app_data_dir.join("downloads");
        let mut value = if path.exists() {
            let bytes = tokio::fs::read(&path).await?;
            serde_json::from_slice::<RuntimeSettings>(&bytes).map_err(|error| {
                AppError::Configuration(format!("无法读取 settings.json：{error}"))
            })?
        } else {
            RuntimeSettings {
                api_id: None,
                api_hash: None,
                proxy_url: None,
                output_dir: default_output,
                concurrent_downloads: 3,
                message_batch_size: 100,
                skip_large_video_mb: 100,
            }
        };

        if value.api_id.is_none() {
            value.api_id = std::env::var("API_ID")
                .ok()
                .and_then(|raw| raw.parse::<i32>().ok());
        }
        if value.api_hash.is_none() {
            value.api_hash = std::env::var("API_HASH").ok();
        }
        if value.proxy_url.is_none() {
            value.proxy_url = detected_proxy_url()?;
        }

        Ok(Self {
            path,
            value: RwLock::new(value),
        })
    }

    pub async fn get(&self) -> RuntimeSettings {
        self.value.read().await.clone()
    }

    pub async fn public(&self) -> AppSettings {
        self.value.read().await.public()
    }

    pub async fn update(&self, input: SettingsInput) -> AppResult<AppSettings> {
        if !(1..=16).contains(&input.concurrent_downloads) {
            return Err(AppError::Configuration(
                "并发下载数必须在 1 到 16 之间".into(),
            ));
        }
        if !(1..=10_000).contains(&input.message_batch_size) {
            return Err(AppError::Configuration(
                "单次同步消息数必须在 1 到 10000 之间".into(),
            ));
        }
        if input.output_dir.trim().is_empty() {
            return Err(AppError::Configuration("下载目录不能为空".into()));
        }

        let mut settings = self.value.write().await;
        settings.api_id = input.api_id;
        if let Some(hash) = input.api_hash.filter(|hash| !hash.trim().is_empty()) {
            settings.api_hash = Some(hash.trim().to_owned());
        }
        settings.proxy_url = normalize_proxy_url(input.proxy_url.as_deref())?;
        settings.output_dir = PathBuf::from(input.output_dir.trim());
        settings.concurrent_downloads = input.concurrent_downloads;
        settings.message_batch_size = input.message_batch_size;
        settings.skip_large_video_mb = input.skip_large_video_mb;

        let serialized = serde_json::to_vec_pretty(&*settings)
            .map_err(|error| AppError::Configuration(error.to_string()))?;
        tokio::fs::write(&self.path, serialized).await?;
        Ok(settings.public())
    }
}

fn normalize_proxy_url(value: Option<&str>) -> AppResult<Option<String>> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.starts_with("socks5://") {
        return Ok(Some(value.to_owned()));
    }
    if value.contains("://") {
        return Err(AppError::Configuration(
            "Telegram 代理仅支持 socks5:// 地址".into(),
        ));
    }
    Ok(Some(format!("socks5://{value}")))
}

fn detected_proxy_url() -> AppResult<Option<String>> {
    if let Ok(value) = std::env::var("TELEGRAM_PROXY_URL") {
        return normalize_proxy_url(Some(&value));
    }
    #[cfg(target_os = "windows")]
    if let Some(value) = windows_proxy_server() {
        return normalize_proxy_url(Some(&value));
    }
    Ok(None)
}

#[cfg(any(target_os = "windows", test))]
fn proxy_endpoint(value: &str) -> Option<&str> {
    if !value.contains('=') {
        return Some(value.trim());
    }
    value.split(';').find_map(|entry| {
        let (protocol, endpoint) = entry.split_once('=')?;
        matches!(protocol.trim(), "socks" | "socks5").then(|| endpoint.trim())
    })
}

#[cfg(target_os = "windows")]
fn windows_proxy_server() -> Option<String> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    let settings = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings")
        .ok()?;
    let enabled: u32 = settings.get_value("ProxyEnable").ok()?;
    if enabled == 0 {
        return None;
    }
    let server: String = settings.get_value("ProxyServer").ok()?;
    proxy_endpoint(&server).map(ToOwned::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_socks_proxy_addresses() {
        assert_eq!(
            normalize_proxy_url(Some("127.0.0.1:7897")).unwrap(),
            Some("socks5://127.0.0.1:7897".into())
        );
        assert!(normalize_proxy_url(Some("http://127.0.0.1:7897")).is_err());
    }

    #[test]
    fn selects_socks_from_windows_proxy_list() {
        assert_eq!(
            proxy_endpoint("http=127.0.0.1:8080;socks=127.0.0.1:1080"),
            Some("127.0.0.1:1080")
        );
    }
}
