use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use grammers_client::media::{Document, Media};
use grammers_client::peer::Peer;
use grammers_client::{Client, SignInError};
use grammers_mtsender::{ConnectionParams, SenderPool};
use grammers_session::types::PeerRef;
use regex::Regex;
use tokio::sync::{Mutex, RwLock};
use tokio::task::JoinHandle;

use crate::config::ConfigStore;
use crate::db::{Database, NewResource};
use crate::error::{AppError, AppResult};
use crate::models::{AuthState, AuthStatus, ResourceKind, SyncResult};
use crate::session_store::FileSession;

const LOGIN_REQUEST_TIMEOUT: Duration = Duration::from_secs(20);

enum PendingLogin {
    Code {
        phone: String,
        token: grammers_client::client::LoginToken,
    },
    Password {
        phone: String,
        token: Box<grammers_client::client::PasswordToken>,
    },
}

pub struct TelegramService {
    config: Arc<ConfigStore>,
    session_path: PathBuf,
    client: RwLock<Option<Client>>,
    runner: Mutex<Option<JoinHandle<()>>>,
    pending: Mutex<Option<PendingLogin>>,
    auth: RwLock<AuthState>,
}

impl TelegramService {
    pub fn new(config: Arc<ConfigStore>, session_path: PathBuf) -> Self {
        Self {
            config,
            session_path,
            client: RwLock::new(None),
            runner: Mutex::new(None),
            pending: Mutex::new(None),
            auth: RwLock::new(AuthState::disconnected()),
        }
    }

    pub async fn initialize(&self) {
        if self.ensure_client().await.is_ok() {
            let _ = tokio::time::timeout(Duration::from_secs(10), self.refresh_auth()).await;
        }
    }

    pub async fn reset(&self) {
        *self.client.write().await = None;
        if let Some(handle) = self.runner.lock().await.take() {
            handle.abort();
        }
        *self.pending.lock().await = None;
        *self.auth.write().await = AuthState::disconnected();
    }

    pub async fn auth_state(&self) -> AuthState {
        self.auth.read().await.clone()
    }

    async fn ensure_client(&self) -> AppResult<Client> {
        if let Some(client) = self.client.read().await.clone() {
            return Ok(client);
        }
        let settings = self.config.get().await;
        let (api_id, _) = settings.telegram_credentials()?;
        let session = Arc::new(
            FileSession::open(&self.session_path)
                .map_err(|error| AppError::Telegram(error.to_string()))?,
        );
        let connection_params = ConnectionParams {
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            proxy_url: settings.proxy_url,
            ..Default::default()
        };
        let SenderPool { runner, handle, .. } =
            SenderPool::with_configuration(session, api_id, connection_params);
        let client = Client::new(handle);
        let runner_handle = tokio::spawn(async move {
            let _ = runner.run().await;
        });
        *self.runner.lock().await = Some(runner_handle);
        *self.client.write().await = Some(client.clone());
        Ok(client)
    }

    async fn connected_client(&self) -> AppResult<Client> {
        let client = self.ensure_client().await?;
        if !client.is_authorized().await.map_err(telegram_error)? {
            return Err(AppError::NotConnected);
        }
        Ok(client)
    }

    async fn refresh_auth(&self) -> AppResult<AuthState> {
        let client = self.ensure_client().await?;
        let next = if client.is_authorized().await.map_err(telegram_error)? {
            let me = client.get_me().await.map_err(telegram_error)?;
            let display_name = [me.first_name(), me.last_name()]
                .into_iter()
                .flatten()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            AuthState {
                status: AuthStatus::Connected,
                display_name: Some(if display_name.is_empty() {
                    me.username().unwrap_or("Telegram 用户").to_owned()
                } else {
                    display_name
                }),
                phone: me.phone().map(ToOwned::to_owned),
                password_hint: None,
            }
        } else {
            AuthState::disconnected()
        };
        *self.auth.write().await = next.clone();
        Ok(next)
    }

    pub async fn request_login_code(&self, phone: String) -> AppResult<AuthState> {
        if phone.trim().is_empty() {
            return Err(AppError::Configuration("请输入国际格式手机号".into()));
        }
        let client = self.ensure_client().await?;
        let (_, api_hash) = self.config.get().await.telegram_credentials()?;
        let phone = phone.trim().to_owned();
        let token = match tokio::time::timeout(
            LOGIN_REQUEST_TIMEOUT,
            client.request_login_code(&phone, &api_hash),
        )
        .await
        {
            Ok(result) => result.map_err(telegram_error)?,
            Err(_) => {
                self.reset().await;
                return Err(AppError::Telegram(
                    "请求验证码超时（20 秒），请检查 SOCKS5 代理设置与网络连接".into(),
                ));
            }
        };
        *self.pending.lock().await = Some(PendingLogin::Code {
            phone: phone.clone(),
            token,
        });
        let state = AuthState {
            status: AuthStatus::CodeRequired,
            display_name: None,
            phone: Some(phone),
            password_hint: None,
        };
        *self.auth.write().await = state.clone();
        Ok(state)
    }

    pub async fn confirm_login(&self, code: String) -> AppResult<AuthState> {
        let pending = self.pending.lock().await.take();
        let Some(PendingLogin::Code { phone, token }) = pending else {
            return Err(AppError::LoginExpired);
        };
        let client = self.ensure_client().await?;
        match client.sign_in(&token, code.trim()).await {
            Ok(_) => self.refresh_auth().await,
            Err(SignInError::PasswordRequired(token)) => {
                let hint = token.hint().map(ToOwned::to_owned);
                *self.pending.lock().await = Some(PendingLogin::Password {
                    phone: phone.clone(),
                    token: Box::new(token),
                });
                let state = AuthState {
                    status: AuthStatus::PasswordRequired,
                    display_name: None,
                    phone: Some(phone),
                    password_hint: hint,
                };
                *self.auth.write().await = state.clone();
                Ok(state)
            }
            Err(error) => Err(AppError::Telegram(error.to_string())),
        }
    }

    pub async fn confirm_password(&self, password: String) -> AppResult<AuthState> {
        let pending = self.pending.lock().await.take();
        let Some(PendingLogin::Password { phone, token }) = pending else {
            return Err(AppError::LoginExpired);
        };
        let client = self.ensure_client().await?;
        match client.check_password(*token, password).await {
            Ok(_) => self.refresh_auth().await,
            Err(error) => {
                *self.auth.write().await = AuthState {
                    status: AuthStatus::Disconnected,
                    display_name: None,
                    phone: Some(phone),
                    password_hint: None,
                };
                Err(AppError::Telegram(error.to_string()))
            }
        }
    }

    pub async fn logout(&self) -> AppResult<AuthState> {
        let client = self.connected_client().await?;
        client.sign_out().await.map_err(telegram_error)?;
        *self.pending.lock().await = None;
        let state = AuthState::disconnected();
        *self.auth.write().await = state.clone();
        Ok(state)
    }

    pub async fn refresh_groups(&self, db: &Database) -> AppResult<()> {
        let client = self.connected_client().await?;
        let mut dialogs = client.iter_dialogs().limit(1000);
        while let Some(dialog) = dialogs.next().await.map_err(telegram_error)? {
            let peer = dialog.peer();
            let Some(id) = peer.id().bot_api_dialog_id() else {
                continue;
            };
            let kind = match peer {
                Peer::User(_) => "user",
                Peer::Group(_) => "group",
                Peer::Channel(_) => "channel",
            };
            let last_message_at = dialog
                .last_message
                .as_ref()
                .map(|message| message.date().to_rfc3339());
            db.upsert_group(
                id,
                peer.name().unwrap_or("未命名会话"),
                peer.username(),
                kind,
                0,
                last_message_at.as_deref(),
            )
            .await?;
        }
        Ok(())
    }

    pub async fn sync_group(
        &self,
        db: &Database,
        group_id: i64,
        limit: usize,
    ) -> AppResult<SyncResult> {
        let client = self.connected_client().await?;
        let peer = find_peer(&client, group_id).await?;
        let url_pattern = Regex::new(r#"https?://[^\s<>\"']+"#).expect("valid URL regex");
        let mut messages = client.iter_messages(peer).limit(limit.clamp(1, 10_000));
        let mut imported_messages = 0;
        let mut imported_resources = 0;

        while let Some(message) = messages.next().await.map_err(telegram_error)? {
            if message.action().is_some() {
                continue;
            }
            let text = message.text().trim();
            let created_at = message.date().to_rfc3339();
            db.upsert_message(group_id, message.id(), text, &created_at)
                .await?;
            imported_messages += 1;

            if !text.is_empty() {
                db.upsert_resource(&NewResource {
                    id: resource_id(group_id, message.id(), ResourceKind::Text, 0),
                    group_id,
                    message_id: message.id(),
                    kind: ResourceKind::Text,
                    text: text.to_owned(),
                    file_name: None,
                    mime_type: Some("text/markdown".into()),
                    size: Some(text.len() as i64),
                    created_at: created_at.clone(),
                })
                .await?;
                imported_resources += 1;

                for (index, matched) in url_pattern.find_iter(text).enumerate() {
                    db.upsert_resource(&NewResource {
                        id: resource_id(group_id, message.id(), ResourceKind::Link, index),
                        group_id,
                        message_id: message.id(),
                        kind: ResourceKind::Link,
                        text: matched
                            .as_str()
                            .trim_end_matches(['.', ',', ')'])
                            .to_owned(),
                        file_name: None,
                        mime_type: Some("text/uri-list".into()),
                        size: None,
                        created_at: created_at.clone(),
                    })
                    .await?;
                    imported_resources += 1;
                }
            }

            if let Some(media) = message.media()
                && let Some(resource) =
                    resource_from_media(group_id, message.id(), text, &created_at, &media)
            {
                db.upsert_resource(&resource).await?;
                imported_resources += 1;
            }
        }

        Ok(SyncResult {
            group_id,
            imported_messages,
            imported_resources,
        })
    }

    pub async fn download_media(
        &self,
        group_id: i64,
        message_id: i32,
        path: &Path,
    ) -> AppResult<()> {
        let client = self.connected_client().await?;
        let peer = find_peer(&client, group_id).await?;
        let mut messages = client
            .get_messages_by_id(peer, &[message_id])
            .await
            .map_err(telegram_error)?;
        let message = messages
            .pop()
            .flatten()
            .ok_or_else(|| AppError::Telegram(format!("消息 {message_id} 已不存在")))?;
        let media = message
            .media()
            .ok_or_else(|| AppError::Telegram(format!("消息 {message_id} 没有媒体")))?;
        client
            .download_media(&media, path)
            .await
            .map_err(telegram_error)
    }
}

async fn find_peer(client: &Client, group_id: i64) -> AppResult<PeerRef> {
    let mut dialogs = client.iter_dialogs().limit(1000);
    while let Some(dialog) = dialogs.next().await.map_err(telegram_error)? {
        if dialog.peer_id().bot_api_dialog_id() == Some(group_id) {
            return Ok(dialog.peer_ref());
        }
    }
    Err(AppError::GroupNotFound(group_id))
}

fn resource_id(group_id: i64, message_id: i32, kind: ResourceKind, index: usize) -> String {
    format!("{group_id}:{message_id}:{}:{index}", kind.as_str())
}

fn classify_document(document: &Document) -> ResourceKind {
    if document.is_animated() {
        return ResourceKind::Gif;
    }
    if let Some(grammers_client::tl::enums::Document::Document(raw)) = &document.raw.document {
        for attribute in &raw.attributes {
            match attribute {
                grammers_client::tl::enums::DocumentAttribute::Audio(audio) if audio.voice => {
                    return ResourceKind::Voice;
                }
                grammers_client::tl::enums::DocumentAttribute::Audio(_) => {
                    return ResourceKind::Audio;
                }
                grammers_client::tl::enums::DocumentAttribute::Video(_) => {
                    return ResourceKind::Video;
                }
                _ => {}
            }
        }
    }
    match document.mime_type().unwrap_or_default() {
        "image/gif" => ResourceKind::Gif,
        mime if mime.starts_with("video/") => ResourceKind::Video,
        mime if mime.starts_with("audio/") => ResourceKind::Audio,
        _ => ResourceKind::File,
    }
}

fn resource_from_media(
    group_id: i64,
    message_id: i32,
    text: &str,
    created_at: &str,
    media: &Media,
) -> Option<NewResource> {
    let (kind, file_name, mime_type, size) = match media {
        Media::Photo(photo) => (
            ResourceKind::Photo,
            Some(format!("{message_id}.jpg")),
            Some("image/jpeg".into()),
            photo.size().map(|value| value as i64),
        ),
        Media::Document(document) => (
            classify_document(document),
            document.name().map(ToOwned::to_owned),
            document.mime_type().map(ToOwned::to_owned),
            document.size().map(|value| value as i64),
        ),
        Media::Sticker(sticker) => (
            ResourceKind::Sticker,
            Some(format!("sticker-{message_id}")),
            sticker.document.mime_type().map(ToOwned::to_owned),
            sticker.document.size().map(|value| value as i64),
        ),
        Media::Poll(_) => (
            ResourceKind::Poll,
            None,
            Some("application/json".into()),
            None,
        ),
        _ => return None,
    };
    Some(NewResource {
        id: resource_id(group_id, message_id, kind, 0),
        group_id,
        message_id,
        kind,
        text: text.to_owned(),
        file_name,
        mime_type,
        size,
        created_at: created_at.to_owned(),
    })
}

fn telegram_error(error: impl std::fmt::Display) -> AppError {
    AppError::Telegram(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_stable_resource_ids() {
        assert_eq!(
            resource_id(-1001, 42, ResourceKind::Photo, 0),
            "-1001:42:photo:0"
        );
    }

    #[tokio::test]
    #[ignore = "requires live Telegram credentials and network access"]
    async fn live_login_request_does_not_spin_forever() {
        let _ = dotenvy::dotenv();
        let directory = tempfile::tempdir().expect("temporary Telegram state");
        let config = Arc::new(
            ConfigStore::load(directory.path())
                .await
                .expect("load Telegram credentials"),
        );
        let telegram = TelegramService::new(config, directory.path().join("telegram.session"));

        let _ = tokio::time::timeout(
            Duration::from_secs(15),
            telegram.request_login_code("not-a-phone".to_owned()),
        )
        .await
        .expect("Telegram login request was still pending after 15 seconds");
    }
}
