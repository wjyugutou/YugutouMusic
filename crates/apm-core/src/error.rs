use thiserror::Error;

/// Unified error type for `apm-core`.
#[derive(Debug, Error)]
pub enum ApmError {
    #[error("网络请求失败: {0}")]
    Http(#[from] reqwest::Error),

    #[error("数据解析失败: {0}")]
    Json(#[from] serde_json::Error),

    #[error("本地文件读写失败: {0}")]
    Io(#[from] std::io::Error),

    #[error("B站接口返回错误 (code={code}): {message}")]
    BiliApi { code: i64, message: String },

    #[error("无效的收藏夹链接或 ID: {0}")]
    InvalidFolderId(String),

    #[error("未找到可用的音频流 ({0})")]
    NoAudioStream(String),

    #[error("需要登录 B站账号才能执行该操作")]
    LoginRequired,

    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, ApmError>;
