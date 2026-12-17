//! Manual redirect handling for ordinary HTTP tools only (ADR-139).
use reqwest::{Client, Method, Request, Response, Url, header};
use std::time::Duration;
use talos_core::tool::{ToolHttpRedirect, ToolHttpRedirectGate};
use tokio::time::{Instant, timeout_at};

const INVALID: &str = "HTTP redirect destination rejected";
const TIMEOUT: &str = "HTTP request deadline exceeded";
const CONFIRM: &str = "HTTP 302 requires fresh user confirmation. Redirect stopped.";

pub(super) fn client() -> Option<Client> {
    std::panic::catch_unwind(|| {
        Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .referer(false)
            .build()
            .ok()
    })
    .ok()
    .flatten()
}

fn destination(current: &Url, headers: &header::HeaderMap) -> Result<Url, &'static str> {
    let mut entries = headers.get_all(header::LOCATION).iter();
    let raw = entries
        .next()
        .and_then(|v| v.to_str().ok())
        .ok_or(INVALID)?;
    if entries.next().is_some()
        || raw.is_empty()
        || raw.len() > 8192
        || raw.bytes().any(|b| b <= b' ' || b == b'\\' || b == 127)
        || raw
            .split('%')
            .skip(1)
            .any(|s| s.len() < 2 || !s.as_bytes()[..2].iter().all(u8::is_ascii_hexdigit))
    {
        return Err(INVALID);
    }
    // Reject malformed authority forms rather than silently normalizing
    // empty credentials or a missing host into a different destination.
    if let Some(authority) = raw.strip_prefix("//").or_else(|| {
        let (scheme, rest) = raw.split_once(':')?;
        (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
            .then(|| rest.strip_prefix("//").unwrap_or_default())
    }) {
        let host = authority.split(['/', '?', '#']).next().ok_or(INVALID)?;
        if host.is_empty() || host.contains('@') {
            return Err(INVALID);
        }
    }
    let mut target = current.join(raw).map_err(|_| INVALID)?;
    target.set_fragment(None);
    if !matches!(target.scheme(), "http" | "https")
        || (current.scheme() == "https" && target.scheme() != "https")
        || target
            .host_str()
            .is_none_or(|host| host.is_empty() || host.len() > 253)
        || !target.username().is_empty()
        || target.password().is_some()
        || target.as_str().len() > 8192
    {
        return Err(INVALID);
    }
    Ok(target)
}

fn next_method(code: u16, method: &Method, body: bool) -> Result<Method, &'static str> {
    // Match tower-http's POST conversion and 303 handling. Do not replay
    // a write or a request body on a server-selected route.
    if (code == 303 && method != Method::HEAD)
        || (matches!(code, 301 | 302) && method == Method::POST)
    {
        Ok(Method::GET)
    } else if matches!(*method, Method::GET | Method::HEAD) && (!body || code == 303) {
        Ok(method.clone())
    } else {
        Err("HTTP redirect would replay an unsafe method or body")
    }
}

/// The pending request remains exclusively owned here across each approval.
/// The same deadline covers user input, redirects and the final response body.
pub(super) async fn send(
    client: &Client,
    mut request: Request,
    limit: usize,
    timeout: Duration,
    gate: Option<&dyn ToolHttpRedirectGate>,
    skip_address_check: bool,
) -> Result<Response, &'static str> {
    let deadline = Instant::now() + timeout;
    timeout_at(deadline, async {
        let mut hops = 0;
        loop {
            let from = request.url().clone();
            let method = request.method().clone();
            let had_body = request.body().is_some();
            let mut headers = request.headers().clone();
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(TIMEOUT);
            }
            *request.timeout_mut() = Some(remaining);
            let response = client
                .execute(request)
                .await
                .map_err(|_| "HTTP request failed")?;
            let status = response.status().as_u16();
            if !matches!(status, 301 | 302 | 303 | 307 | 308) {
                return Ok(response);
            }
            if hops >= limit {
                return Err("HTTP redirect limit reached");
            }
            hops += 1;
            let to = destination(&from, response.headers())?;
            drop(response);
            let next = next_method(status, &method, had_body)?;
            let from_origin = from.origin().ascii_serialization();
            let to_origin = to.origin().ascii_serialization();
            if from_origin != to_origin {
                headers.clear();
            } else {
                for key in [
                    header::CONTENT_TYPE,
                    header::CONTENT_LENGTH,
                    header::CONTENT_ENCODING,
                    header::CONTENT_LANGUAGE,
                    header::CONTENT_LOCATION,
                    header::CONTENT_RANGE,
                    header::TRAILER,
                    header::TRANSFER_ENCODING,
                    header::REFERER,
                ] {
                    headers.remove(key);
                }
            }
            request = client
                .request(next, to)
                .headers(headers)
                .build()
                .map_err(|_| INVALID)?;
            let host = request.url().host_str().ok_or(INVALID)?;
            if !skip_address_check {
                crate::http_request::check_ssrf_host(host)
                    .await
                    .map_err(|_| INVALID)?;
            }
            let allowed = match gate {
                Some(gate) => {
                    gate.allow(ToolHttpRedirect {
                        status,
                        from_origin: &from_origin,
                        to_origin: &to_origin,
                        host,
                        previous_method: method.as_str(),
                        method: request.method().as_str(),
                        dropped_body: had_body,
                    })
                    .await
                }
                None => status != 302,
            };
            if !allowed {
                return Err(if status == 302 { CONFIRM } else { INVALID });
            }
        }
    })
    .await
    .map_err(|_| TIMEOUT)?
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn accepts_only_an_unambiguous_http_location_without_a_downgrade() {
        let base = Url::parse("https://example.org/path/first").expect("url");
        let mut headers = header::HeaderMap::new();
        assert!(destination(&base, &headers).is_err());
        for raw in [
            "",
            "/bad space",
            "/bad%2",
            "/bad%zz",
            r"\\example.org",
            "file:///file",
            "http://example.org/next",
            "https:///other",
            "https:other",
            "//@example.org",
            "https://user:pw@example.org/next",
            "//other:bad/path",
        ] {
            headers.insert(header::LOCATION, raw.parse().expect("header"));
            assert!(destination(&base, &headers).is_err(), "{raw}");
        }
        headers.insert(
            header::LOCATION,
            "../next?q=1#fragment".parse().expect("valid"),
        );
        assert_eq!(
            destination(&base, &headers).expect("next").as_str(),
            "https://example.org/next?q=1"
        );
        headers.append(header::LOCATION, "/next".parse().expect("second"));
        assert!(destination(&base, &headers).is_err());
    }

    #[test]
    fn never_replays_an_unsafe_method_or_payload() {
        for code in [301, 302, 303, 307, 308] {
            for method in [Method::GET, Method::HEAD] {
                assert_eq!(next_method(code, &method, false).expect("safe"), method);
            }
            if matches!(code, 301..=303) {
                assert_eq!(
                    next_method(code, &Method::POST, true).expect("convert"),
                    Method::GET
                );
            } else {
                assert!(next_method(code, &Method::POST, true).is_err());
            }
            for method in [Method::DELETE, Method::PATCH, Method::PUT, Method::GET] {
                assert_eq!(next_method(code, &method, true).is_ok(), code == 303);
            }
        }
    }

    struct Permit;
    #[async_trait::async_trait]
    impl ToolHttpRedirectGate for Permit {
        async fn allow(&self, hop: ToolHttpRedirect<'_>) -> bool {
            assert_eq!(hop.status, 302);
            assert_ne!(hop.from_origin, hop.to_origin);
            assert!(hop.dropped_body);
            assert_eq!(hop.previous_method, "POST");
            assert_eq!(hop.method, "GET");
            true
        }
    }

    #[tokio::test]
    async fn approved_cross_origin_hop_drops_body_and_caller_headers() {
        let first = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("first");
        let second = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("second");
        let url = format!("http://{}/first", first.local_addr().expect("address"));
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("client");
        let request = client
            .post(url)
            .header("x-caller", "private")
            .header("content-type", "text/plain")
            .header(header::REFERER, "https://example.org")
            .body("private")
            .build()
            .expect("request");
        let peer = async {
            let (mut a, _) = first.accept().await.expect("initial request");
            crate::http_test_support::read_request_headers(&mut a)
                .await
                .expect("headers");
            let mut body = [0; 7];
            a.read_exact(&mut body).await.expect("body");
            assert_eq!(&body, b"private");
            a.write_all(format!("HTTP/1.1 302 Found\r\nLocation: http://{}/next\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",second.local_addr().expect("address")).as_bytes()).await.expect("redirect");
            let (mut b, _) = second.accept().await.expect("followup");
            let mut bytes = Vec::new();
            while !bytes.ends_with(b"\r\n\r\n") {
                assert!(bytes.len() < 8192);
                bytes.push(b.read_u8().await.expect("byte"));
            }
            let headers = String::from_utf8(bytes).expect("text").to_ascii_lowercase();
            assert!(headers.starts_with("get /next http/1.1\r\n"));
            for field in [
                "x-caller",
                "private",
                "referer",
                "content-type",
                "content-length",
                "transfer-encoding",
            ] {
                assert!(!headers.contains(field), "{field}");
            }
            b.write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n")
                .await
                .expect("response");
        };
        let (result, ()) = tokio::time::timeout(Duration::from_secs(10), async {
            tokio::join!(
                send(
                    &client,
                    request,
                    1,
                    Duration::from_secs(5),
                    Some(&Permit),
                    true
                ),
                peer
            )
        })
        .await
        .expect("bounded fixture");
        assert_eq!(result.expect("response").status().as_u16(), 204);
    }
}
