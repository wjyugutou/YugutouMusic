use serde::Deserialize;

use crate::error::{ApmError, Result};
use crate::http::build_github_api_client;

/// Downloadable asset attached to a GitHub release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseAsset {
    pub name: String,
    pub size: u64,
    pub download_url: String,
}

/// Clean domain summary of a GitHub Release (no raw API DTO exposure).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    /// Normalized semantic version string without a leading `v`/`V`.
    pub version: String,
    pub name: String,
    pub body: String,
    pub html_url: String,
    /// ISO-8601 date prefix (`YYYY-MM-DD`) when available.
    pub published_date: Option<String>,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubReleaseDto {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GithubAssetDto>,
}

#[derive(Debug, Deserialize)]
struct GithubAssetDto {
    #[serde(default)]
    name: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    browser_download_url: String,
}

/// Fetches the latest non-draft, non-prerelease GitHub release for `repo` (e.g. `"owner/name"`).
pub async fn fetch_latest_github_release(repo: &str) -> Result<ReleaseInfo> {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let client = build_github_api_client();
    fetch_release_from_url(&client, &url).await
}

async fn fetch_release_from_url(client: &reqwest::Client, url: &str) -> Result<ReleaseInfo> {
    let resp = client.get(url).send().await?;
    let status = resp.status();
    if !status.is_success() {
        return Err(ApmError::Other(format!(
            "GitHub Releases HTTP {}",
            status.as_u16()
        )));
    }

    let dto: GithubReleaseDto = resp.json().await?;
    let tag_name = dto.tag_name.trim().to_owned();
    let version = normalize_version(&tag_name).to_owned();
    if version.is_empty() {
        return Err(ApmError::Other("GitHub release missing tag_name".into()));
    }

    let published_date = dto
        .published_at
        .as_deref()
        .map(str::trim)
        .filter(|s| s.len() >= 10)
        .map(|s| s[..10].to_owned());

    let assets = dto
        .assets
        .into_iter()
        .filter(|a| !a.name.is_empty() && !a.browser_download_url.is_empty())
        .map(|a| ReleaseAsset {
            name: a.name,
            size: a.size,
            download_url: a.browser_download_url,
        })
        .collect();

    Ok(ReleaseInfo {
        tag_name,
        version,
        name: dto.name.unwrap_or_default().trim().to_owned(),
        body: dto.body.unwrap_or_default().trim().to_owned(),
        html_url: dto.html_url.trim().to_owned(),
        published_date,
        assets,
    })
}

/// Strips an optional leading `v`/`V` and surrounding whitespace from a version string.
pub fn normalize_version(raw: &str) -> &str {
    let trimmed = raw.trim();
    trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SemverKey {
    major: u64,
    minor: u64,
    patch: u64,
    prerelease: Option<String>,
}

fn parse_semver(raw: &str) -> Option<SemverKey> {
    let normalized = normalize_version(raw);
    if normalized.is_empty() {
        return None;
    }
    let without_build = normalized.split('+').next().unwrap_or(normalized);
    let (core, pre) = match without_build.split_once('-') {
        Some((c, p)) => (c, (!p.is_empty()).then(|| p.to_owned())),
        None => (without_build, None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(SemverKey {
        major,
        minor,
        patch,
        prerelease: pre,
    })
}

/// Compares two SemVer 2.0.0 pre-release strings dot-segment by dot-segment.
/// Numeric identifiers compare numerically; numeric identifiers always have lower
/// precedence than non-numeric identifiers; shorter sets have lower precedence.
fn compare_prerelease(a: &str, b: &str) -> std::cmp::Ordering {
    let mut a_parts = a.split('.');
    let mut b_parts = b.split('.');
    loop {
        match (a_parts.next(), b_parts.next()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(ap), Some(bp)) => {
                let ord = match (ap.parse::<u64>(), bp.parse::<u64>()) {
                    (Ok(an), Ok(bn)) => an.cmp(&bn),
                    (Ok(_), Err(_)) => std::cmp::Ordering::Less,
                    (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
                    (Err(_), Err(_)) => ap.cmp(bp),
                };
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

/// Returns `true` when `candidate` is strictly newer than `current` under SemVer rules.
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    let (Some(cur), Some(cand)) = (parse_semver(current), parse_semver(candidate)) else {
        return false;
    };
    let core_cmp = (cand.major, cand.minor, cand.patch).cmp(&(cur.major, cur.minor, cur.patch));
    match core_cmp {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => match (&cur.prerelease, &cand.prerelease) {
            // Stable release is newer than a pre-release of the same version.
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => false,
            (Some(a), Some(b)) => compare_prerelease(b, a) == std::cmp::Ordering::Greater,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::build_test_github_api_client;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn semver_comparison_handles_prefixes_and_prereleases() {
        assert!(is_newer_version("0.3.0", "v0.4.0"));
        assert!(is_newer_version("v0.3.0", "0.3.1"));
        assert!(is_newer_version("0.3.0-rc.1", "0.3.0"));
        assert!(is_newer_version("0.3.0-alpha.1", "0.3.0-beta.1"));
        assert!(is_newer_version("0.4.0-rc.2", "0.4.0-rc.10"));
        assert!(is_newer_version("0.4.0-rc.1", "0.4.0-rc.1.1"));
        assert!(!is_newer_version("0.4.0-rc.10", "0.4.0-rc.2"));
        assert!(!is_newer_version("0.3.0", "v0.3.0"));
        assert!(!is_newer_version("0.4.0", "0.3.9"));
        assert!(!is_newer_version("0.3.0", "0.3.0-rc.1"));
        assert!(!is_newer_version("0.3.0", "invalid"));
    }

    async fn spawn_mock_http(response: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            if let Ok((mut socket, _)) = listener.accept().await {
                let mut buf = [0u8; 1024];
                let _ = socket.read(&mut buf).await;
                let _ = socket.write_all(response.as_bytes()).await;
                let _ = socket.shutdown().await;
            }
        });
        format!("http://{addr}/repos/wjyugutou/YugutouMusic/releases/latest")
    }

    #[tokio::test]
    async fn parses_valid_github_release_payload() {
        let body = r#"{
            "tag_name": "v0.4.0",
            "name": "v0.4.0 Release",
            "body": "- Feature A\n- Fix B",
            "html_url": "https://github.com/wjyugutou/YugutouMusic/releases/tag/v0.4.0",
            "published_at": "2026-12-26T12:00:00Z",
            "assets": [
                {
                    "name": "YugutouMusic-Setup-v0.4.0.exe",
                    "size": 44879052,
                    "browser_download_url": "https://example.com/setup.exe"
                }
            ]
        }"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let leaked: &'static str = Box::leak(resp.into_boxed_str());
        let url = spawn_mock_http(leaked).await;

        let client = build_test_github_api_client();
        let info = fetch_release_from_url(&client, &url).await.unwrap();
        assert_eq!(info.tag_name, "v0.4.0");
        assert_eq!(info.version, "0.4.0");
        assert_eq!(info.published_date.as_deref(), Some("2026-12-26"));
        assert_eq!(info.assets.len(), 1);
        assert_eq!(info.assets[0].name, "YugutouMusic-Setup-v0.4.0.exe");
        assert_eq!(info.assets[0].size, 44_879_052);
    }

    #[tokio::test]
    async fn rejects_http_error_and_truncated_json() {
        let url_403 = spawn_mock_http(
            "HTTP/1.1 403 Forbidden\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}",
        )
        .await;
        let client = build_test_github_api_client();
        let err = fetch_release_from_url(&client, &url_403).await.unwrap_err();
        assert!(err.to_string().contains("403"));

        let url_trunc = spawn_mock_http(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{\"tag_name\":\"v0.4",
        )
        .await;
        assert!(fetch_release_from_url(&client, &url_trunc).await.is_err());
    }
}
