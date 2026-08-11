use std::collections::HashMap;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKind {
    Text,
    Photo,
    Video,
    Audio,
    Voice,
    Gif,
    Sticker,
    File,
    Link,
    Poll,
}

impl ResourceKind {
    pub const ALL: [Self; 10] = [
        Self::Text,
        Self::Photo,
        Self::Video,
        Self::Audio,
        Self::Voice,
        Self::Gif,
        Self::Sticker,
        Self::File,
        Self::Link,
        Self::Poll,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Photo => "photo",
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Voice => "voice",
            Self::Gif => "gif",
            Self::Sticker => "sticker",
            Self::File => "file",
            Self::Link => "link",
            Self::Poll => "poll",
        }
    }

    pub fn subdir(self) -> &'static str {
        match self {
            Self::Text => "messages",
            Self::Photo => "photos",
            Self::Video => "videos",
            Self::Audio => "audio",
            Self::Voice => "voice",
            Self::Gif => "gifs",
            Self::Sticker => "stickers",
            Self::File => "files",
            Self::Link => "links",
            Self::Poll => "polls",
        }
    }
}

impl FromStr for ResourceKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == value)
            .ok_or_else(|| format!("unknown resource kind: {value}"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub api_id: Option<i32>,
    pub api_hash_set: bool,
    pub proxy_url: Option<String>,
    pub output_dir: String,
    pub concurrent_downloads: usize,
    pub message_batch_size: usize,
    pub skip_large_video_mb: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SettingsInput {
    pub api_id: Option<i32>,
    pub api_hash: Option<String>,
    pub proxy_url: Option<String>,
    pub output_dir: String,
    pub concurrent_downloads: usize,
    pub message_batch_size: usize,
    pub skip_large_video_mb: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthStatus {
    Disconnected,
    CodeRequired,
    PasswordRequired,
    Connected,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthState {
    pub status: AuthStatus,
    pub display_name: Option<String>,
    pub phone: Option<String>,
    pub password_hint: Option<String>,
}

impl AuthState {
    pub fn disconnected() -> Self {
        Self {
            status: AuthStatus::Disconnected,
            display_name: None,
            phone: None,
            password_hint: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct GroupSummary {
    pub id: i64,
    pub title: String,
    pub username: Option<String>,
    pub kind: String,
    pub unread_count: i64,
    pub last_message_at: Option<String>,
    pub synced_messages: i64,
    pub synced_resources: i64,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ResourceItem {
    pub id: String,
    pub group_id: i64,
    pub message_id: i32,
    pub kind: String,
    pub text: String,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub size: Option<i64>,
    pub created_at: String,
    pub local_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadTask {
    pub id: String,
    pub group_id: i64,
    pub title: String,
    pub status: TaskStatus,
    pub completed: usize,
    pub total: usize,
    pub skipped: usize,
    pub current_file: Option<String>,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardSnapshot {
    pub settings: AppSettings,
    pub auth: AuthState,
    pub groups: Vec<GroupSummary>,
    pub tasks: Vec<DownloadTask>,
    pub resource_counts: HashMap<ResourceKind, i64>,
    pub downloaded_counts: HashMap<ResourceKind, i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncResult {
    pub group_id: i64,
    pub imported_messages: usize,
    pub imported_resources: usize,
}
