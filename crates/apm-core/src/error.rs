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

impl ApmError {
    /// Returns true if the error indicates missing or expired Bilibili login credentials.
    pub fn is_auth_expired(&self) -> bool {
        matches!(
            self,
            Self::LoginRequired | Self::BiliApi { code: -101, .. }
        )
    }

    /// Returns true if the error indicates Bilibili/HTTP rate limiting or risk-control throttling.
    pub fn is_rate_limited(&self) -> bool {
        match self {
            Self::BiliApi {
                code: -412 | -509, ..
            } => true,
            Self::Http(err) => err.status() == Some(reqwest::StatusCode::TOO_MANY_REQUESTS),
            _ => false,
        }
    }

    /// Returns true if Bilibili rejected the WBI signature (expired mixin key or risk check).
    pub fn is_wbi_rejected(&self) -> bool {
        matches!(
            self,
            Self::BiliApi {
                code: -403 | -352,
                ..
            }
        )
    }

    /// Returns true if the failure is transient and safe to retry.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Http(err) => {
                if let Some(status) = err.status() {
                    status == reqwest::StatusCode::TOO_MANY_REQUESTS
                        || status == reqwest::StatusCode::REQUEST_TIMEOUT
                        || status.is_server_error()
                } else {
                    err.is_timeout() || err.is_connect() || err.is_body() || err.is_request()
                }
            }
            Self::BiliApi {
                code: -412 | -509 | -500 | -504 | -403 | -352,
                ..
            } => true,
            Self::Io(err) => matches!(
                err.kind(),
                std::io::ErrorKind::TimedOut
                    | std::io::ErrorKind::Interrupted
                    | std::io::ErrorKind::WouldBlock
                    | std::io::ErrorKind::ConnectionReset
                    | std::io::ErrorKind::ConnectionAborted
                    | std::io::ErrorKind::UnexpectedEof
            ),
            _ => false,
        }
    }
}

pub type Result<T> = std::result::Result<T, ApmError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_auth_rate_limit_wbi_and_retryable_errors() {
        assert!(ApmError::LoginRequired.is_auth_expired());
        assert!(
            ApmError::BiliApi {
                code: -101,
                message: "账号未登录".into()
            }
            .is_auth_expired()
        );
        assert!(
            !ApmError::BiliApi {
                code: -404,
                message: "not found".into()
            }
            .is_auth_expired()
        );

        let rl_412 = ApmError::BiliApi {
            code: -412,
            message: "请求被拦截".into(),
        };
        let rl_509 = ApmError::BiliApi {
            code: -509,
            message: "请求过于频繁".into(),
        };
        assert!(rl_412.is_rate_limited());
        assert!(rl_509.is_rate_limited());
        assert!(rl_412.is_retryable());
        assert!(rl_509.is_retryable());

        let wbi_403 = ApmError::BiliApi {
            code: -403,
            message: "访问权限不足".into(),
        };
        let wbi_352 = ApmError::BiliApi {
            code: -352,
            message: "风控校验失败".into(),
        };
        assert!(wbi_403.is_wbi_rejected());
        assert!(wbi_352.is_wbi_rejected());
        assert!(wbi_403.is_retryable());

        let io_timeout = ApmError::Io(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "timed out",
        ));
        assert!(io_timeout.is_retryable());

        let io_not_found = ApmError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "missing",
        ));
        assert!(!io_not_found.is_retryable());
        assert!(!ApmError::InvalidFolderId("bad".into()).is_retryable());
        assert!(!ApmError::NoAudioStream("none".into()).is_retryable());
    }
}
