use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderValue, ORIGIN, REFERER, USER_AGENT};

pub const BILI_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
pub const BILI_REFERER: &str = "https://www.bilibili.com/";
pub const BILI_ORIGIN: &str = "https://www.bilibili.com";

pub const LRCLIB_USER_AGENT: &str = concat!(
    "YugutouMusic/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/wjyugutou/YugutouMusic)"
);

pub const GITHUB_API_ACCEPT: &str = "application/vnd.github+json";

pub(crate) const BILI_CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
pub(crate) const BILI_API_TIMEOUT: Duration = Duration::from_secs(20);
pub(crate) const MEDIA_CHUNK_IDLE_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const LRCLIB_TIMEOUT: Duration = Duration::from_secs(8);
pub(crate) const GITHUB_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
pub(crate) const GITHUB_API_TIMEOUT: Duration = Duration::from_secs(15);

fn bili_default_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static(BILI_USER_AGENT));
    headers.insert(REFERER, HeaderValue::from_static(BILI_REFERER));
    headers.insert(ORIGIN, HeaderValue::from_static(BILI_ORIGIN));
    headers
}

/// 构建带有标准防盗链请求头和超时配置的 B站 Web API 客户端。
pub(crate) fn build_bili_api_client() -> reqwest::Client {
    reqwest::Client::builder()
        .default_headers(bili_default_headers())
        .connect_timeout(BILI_CONNECT_TIMEOUT)
        .timeout(BILI_API_TIMEOUT)
        .build()
        .expect("failed to build Bilibili API reqwest client")
}

/// 构建 B站媒体流下载客户端。
///
/// 刻意不设置全局总请求超时，避免较大的 Hi-Res FLAC 下载在 20s 时被截断；
/// 改由调用方按数据块空闲超时进行控制。
pub(crate) fn build_bili_media_client() -> reqwest::Client {
    reqwest::Client::builder()
        .default_headers(bili_default_headers())
        .connect_timeout(BILI_CONNECT_TIMEOUT)
        .build()
        .expect("failed to build Bilibili media reqwest client")
}

/// 构建独立的 LRCLIB HTTP 客户端（不携带 B站请求头）。
pub(crate) fn build_lrclib_client() -> reqwest::Client {
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static(LRCLIB_USER_AGENT));
    reqwest::Client::builder()
        .default_headers(headers)
        .connect_timeout(LRCLIB_TIMEOUT)
        .timeout(LRCLIB_TIMEOUT)
        .build()
        .expect("failed to build LRCLIB reqwest client")
}

/// 构建 GitHub Releases API 客户端（启用系统代理）。
pub(crate) fn build_github_api_client() -> reqwest::Client {
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static(LRCLIB_USER_AGENT));
    headers.insert(
        reqwest::header::ACCEPT,
        HeaderValue::from_static(GITHUB_API_ACCEPT),
    );
    reqwest::Client::builder()
        .default_headers(headers)
        .connect_timeout(GITHUB_CONNECT_TIMEOUT)
        .timeout(GITHUB_API_TIMEOUT)
        .build()
        .expect("failed to build GitHub API reqwest client")
}

#[cfg(test)]
pub(crate) fn build_test_github_api_client() -> reqwest::Client {
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static(LRCLIB_USER_AGENT));
    headers.insert(
        reqwest::header::ACCEPT,
        HeaderValue::from_static(GITHUB_API_ACCEPT),
    );
    reqwest::Client::builder()
        .default_headers(headers)
        .connect_timeout(GITHUB_CONNECT_TIMEOUT)
        .timeout(GITHUB_API_TIMEOUT)
        .no_proxy()
        .build()
        .expect("failed to build test GitHub API reqwest client")
}

#[cfg(test)]
pub(crate) fn build_test_bili_api_client() -> reqwest::Client {
    reqwest::Client::builder()
        .default_headers(bili_default_headers())
        .connect_timeout(BILI_CONNECT_TIMEOUT)
        .timeout(BILI_API_TIMEOUT)
        .no_proxy()
        .build()
        .expect("failed to build test Bilibili API reqwest client")
}

#[cfg(test)]
pub(crate) fn build_test_bili_media_client() -> reqwest::Client {
    reqwest::Client::builder()
        .default_headers(bili_default_headers())
        .connect_timeout(BILI_CONNECT_TIMEOUT)
        .no_proxy()
        .build()
        .expect("failed to build test Bilibili media reqwest client")
}

#[cfg(test)]
pub(crate) fn build_test_lrclib_client() -> reqwest::Client {
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static(LRCLIB_USER_AGENT));
    reqwest::Client::builder()
        .default_headers(headers)
        .connect_timeout(LRCLIB_TIMEOUT)
        .timeout(LRCLIB_TIMEOUT)
        .no_proxy()
        .build()
        .expect("failed to build test LRCLIB reqwest client")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lrclib_user_agent_uses_package_version() {
        assert!(LRCLIB_USER_AGENT.starts_with(&format!("YugutouMusic/{} ", env!("CARGO_PKG_VERSION"))));
        assert!(LRCLIB_USER_AGENT.contains("https://github.com/wjyugutou/YugutouMusic"));
    }

    #[test]
    fn http_client_factories_succeed() {
        let _api = build_bili_api_client();
        let _media = build_bili_media_client();
        let _lrclib = build_lrclib_client();
    }
}
