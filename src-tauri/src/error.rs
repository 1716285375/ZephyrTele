use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("配置错误：{0}")]
    Configuration(String),
    #[error("尚未连接 Telegram")]
    NotConnected,
    #[error("找不到群组 {0}")]
    GroupNotFound(i64),
    #[error("认证状态已过期，请重新开始登录")]
    LoginExpired,
    #[error("Telegram 请求失败：{0}")]
    Telegram(String),
    #[error("数据库操作失败：{0}")]
    Database(#[from] sqlx::Error),
    #[error("文件操作失败：{0}")]
    Io(#[from] std::io::Error),
    #[error("数据序列化失败：{0}")]
    Json(#[from] serde_json::Error),
    #[error("内部错误：{0}")]
    Internal(#[from] anyhow::Error),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
