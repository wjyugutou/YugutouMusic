use std::net::IpAddr;
use std::time::Duration;

use reqwest::header::{ACCEPT_ENCODING, CONTENT_LENGTH, CONTENT_RANGE, LOCATION, RANGE};
use reqwest::redirect::Policy;
use reqwest::{Client, StatusCode};
use url::Url;

const MAX_REDIRECTS: usize = 20;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const STALL_TIMEOUT: Duration = Duration::from_secs(60);

/// Downloads an update resource using `reqwest` with `system-proxy` enabled.
///
/// Matches `nsh_core::runtime::UpdaterTransport`: blocks the caller's thread,
/// follows redirects manually while preserving `Range` and
/// `Accept-Encoding: identity`, and streams raw bytes into `sink`.
pub fn get(
    url: &str,
    from: u64,
    sink: &mut dyn FnMut(u64, &[u8], Option<u64>) -> Result<(), String>,
) -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(|err| format!("failed to build updater runtime: {err}"))?;

    runtime.block_on(fetch(url, from, sink))
}

async fn fetch(
    url: &str,
    from: u64,
    sink: &mut dyn FnMut(u64, &[u8], Option<u64>) -> Result<(), String>,
) -> Result<(), String> {
    // Build per download so proxy changes in OS settings take effect on the next check.
    let client = Client::builder()
        .redirect(Policy::none())
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
        .map_err(|err| format!("failed to build updater HTTP client: {err}"))?;

    let mut current = Url::parse(url).map_err(|err| format!("invalid updater URL {url:?}: {err}"))?;

    for hops in 0..=MAX_REDIRECTS {
        let mut req = client
            .get(current.clone())
            .header(ACCEPT_ENCODING, "identity");
        if from > 0 {
            req = req.header(RANGE, format!("bytes={from}-"));
        }

        let mut resp = tokio::time::timeout(STALL_TIMEOUT, req.send())
            .await
            .map_err(|_| {
                format!(
                    "download stalled (no headers for {}s)",
                    STALL_TIMEOUT.as_secs()
                )
            })?
            .map_err(|err| err.to_string())?;

        let status = resp.status();
        if status.is_redirection()
            && let Some(location) = resp
                .headers()
                .get(LOCATION)
                .and_then(|value| value.to_str().ok())
        {
            if hops == MAX_REDIRECTS {
                return Err("too many redirects".to_owned());
            }
            let next = current
                .join(location.trim())
                .map_err(|err| format!("invalid redirect URL {location:?}: {err}"))?;
            if !redirect_allowed(&current, &next) {
                return Err(format!(
                    "redirect to non-HTTPS URL {next} (plain HTTP stays on the feed's origin)"
                ));
            }
            current = next;
            continue;
        }

        let content_length = resp
            .headers()
            .get(CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse::<u64>().ok());

        let (expected_body, mut at, total) = if from > 0 && status == StatusCode::PARTIAL_CONTENT {
            let valid = resp
                .headers()
                .get(CONTENT_RANGE)
                .and_then(|value| value.to_str().ok())
                .and_then(parse_content_range)
                .filter(|range| {
                    range.start == from && content_length.is_none_or(|cl| cl == range.len)
                });
            match valid {
                Some(range) => (Some(range.len), range.start, range.total),
                // Server did not return the requested range: emit nothing.
                None => return Ok(()),
            }
        } else if from > 0 && status == StatusCode::RANGE_NOT_SATISFIABLE {
            return Ok(());
        } else if status == StatusCode::OK {
            (content_length, 0, content_length)
        } else {
            return Err(format!("HTTP {}", status.as_u16()));
        };

        let mut received_body = 0u64;
        loop {
            let chunk = tokio::time::timeout(STALL_TIMEOUT, resp.chunk())
                .await
                .map_err(|_| {
                    format!(
                        "download stalled (no data for {}s)",
                        STALL_TIMEOUT.as_secs()
                    )
                })?
                .map_err(|err| err.to_string())?;

            let Some(chunk) = chunk else {
                break;
            };
            if chunk.is_empty() {
                continue;
            }
            received_body = received_body.saturating_add(chunk.len() as u64);
            sink(at, &chunk, total)?;
            at = at.saturating_add(chunk.len() as u64);
        }

        if let Some(expected) = expected_body
            && received_body < expected
        {
            return Err(format!(
                "truncated response ({received_body} of {expected} bytes)"
            ));
        }

        return Ok(());
    }

    Err("too many redirects".to_owned())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ContentRange {
    start: u64,
    len: u64,
    total: Option<u64>,
}

fn parse_content_range(value: &str) -> Option<ContentRange> {
    let parse_digits = |s: &str| -> Option<u64> {
        (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse().ok())
            .flatten()
    };
    let (unit, rest) = value.trim().split_once(' ')?;
    if !unit.eq_ignore_ascii_case("bytes") {
        return None;
    }
    let (range, total) = rest.trim_start().split_once('/')?;
    let (start, end) = range.split_once('-')?;
    let start = parse_digits(start)?;
    let end = parse_digits(end)?;
    if start > end {
        return None;
    }
    let len = end.checked_sub(start)?.checked_add(1)?;
    let total = if total == "*" {
        None
    } else {
        let total = parse_digits(total)?;
        if end >= total {
            return None;
        }
        Some(total)
    };
    Some(ContentRange { start, len, total })
}

fn redirect_allowed(from: &Url, to: &Url) -> bool {
    if to.scheme().eq_ignore_ascii_case("https") {
        return true;
    }
    if !to.scheme().eq_ignore_ascii_case("http") {
        return false;
    }
    if is_loopback(to) {
        return true;
    }
    from.scheme().eq_ignore_ascii_case("http") && from.origin() == to.origin()
}

fn is_loopback(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    let unbracketed = host.trim_start_matches('[').trim_end_matches(']');
    unbracketed.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_and_rejects_invalid_content_range() {
        assert_eq!(
            parse_content_range("bytes 10-19/100"),
            Some(ContentRange {
                start: 10,
                len: 10,
                total: Some(100),
            })
        );
        assert_eq!(
            parse_content_range("BYTES 0-4/*"),
            Some(ContentRange {
                start: 0,
                len: 5,
                total: None,
            })
        );
        assert_eq!(parse_content_range("bytes 10-5/100"), None);
        assert_eq!(parse_content_range("bytes 0-10/10"), None);
        assert_eq!(parse_content_range("items 0-1/2"), None);
    }

    #[test]
    fn checks_redirect_scheme_and_origin() {
        let https = Url::parse("https://github.com/a/b").unwrap();
        let cdn = Url::parse("https://objects.githubusercontent.com/c").unwrap();
        let plain = Url::parse("http://example.com/c").unwrap();
        let http_feed = Url::parse("http://updates.example.com/feed.json").unwrap();
        let same_origin = Url::parse("http://updates.example.com/app.zip").unwrap();
        let other_port = Url::parse("http://updates.example.com:8080/app.zip").unwrap();
        let loopback = Url::parse("http://127.0.0.1:9000/app.zip").unwrap();
        let loopback_v6 = Url::parse("http://[::1]:9000/app.zip").unwrap();

        assert!(redirect_allowed(&https, &cdn));
        assert!(!redirect_allowed(&https, &plain));
        assert!(redirect_allowed(&http_feed, &same_origin));
        assert!(!redirect_allowed(&http_feed, &other_port));
        assert!(redirect_allowed(&https, &loopback));
        assert!(redirect_allowed(&https, &loopback_v6));
    }
}
