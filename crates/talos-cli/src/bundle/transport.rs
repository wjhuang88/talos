//! One frozen DNS answer per authorized origin, one shared command budget.
use reqwest::{StatusCode, Url, header};
use std::{
    net::{IpAddr, SocketAddr, ToSocketAddrs},
    time::Duration,
};
use talos_plugin::signed::Error;
use tokio::sync::oneshot;

// Two inspections on apply. Each reads up to 64 roots, probes one more,
// then reads timestamp, snapshot and targets. At most one payload follows.
const INSPECTION: usize = 64 + 1 + 3;
const MAX_REQUESTS: usize = 2 * INSPECTION + 1;
const MIRROR_REQUESTS: usize = MAX_REQUESTS + INSPECTION + 1;
const MAX_METADATA: usize = 16 * 1024 * 1024;
const MAX_ADDRESSES: usize = 16;

#[derive(Default)]
pub(super) struct Client {
    connection: Option<(Url, reqwest::Client)>,
    alternate: Option<String>,
    switched: bool,
    requests: usize,
    metadata: usize,
    #[cfg(test)]
    fixture: Option<(SocketAddr, reqwest::Certificate)>,
    #[cfg(test)]
    alternate_fixture: Option<(SocketAddr, reqwest::Certificate)>,
}

impl Client {
    pub(super) fn allow_mirror(&mut self, primary: &str, alternate: &str) -> Result<(), Error> {
        // Both bases must round-trip through the transport's URL parser
        // before either one is resolved, even if we never switch.
        Self::endpoint(primary)?;
        Self::endpoint(alternate)?;
        self.alternate = Some(alternate.to_owned());
        Ok(())
    }

    fn endpoint(base: &str) -> Result<Url, Error> {
        let url = Url::parse(base).map_err(|_| Error::Endpoint)?;
        if url.domain().is_none()
            || url.scheme() != "https"
            || url.port_or_known_default() != Some(443)
            || url.as_str() != base
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(Error::Endpoint);
        }
        Ok(url)
    }

    async fn connect(&self, base: &str) -> Result<(Url, reqwest::Client), Error> {
        let url = Self::endpoint(base)?;
        let host = url.domain().ok_or(Error::Endpoint)?;
        let builder = reqwest::Client::builder()
            .https_only(true)
            .http1_only()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .referer(false)
            .no_gzip()
            .no_brotli()
            .no_zstd()
            .no_deflate()
            .connect_timeout(Duration::from_secs(5));
        #[cfg(test)]
        if let Some((addr, ca)) = &self.fixture {
            let http = builder
                .resolve(host, *addr)
                .tls_certs_only([ca.clone()])
                .build()
                .map_err(|_| Error::Transport)?;
            return Ok((url, http));
        }
        let addresses = resolve(host, self.alternate.is_some()).await?;
        let http = builder
            .resolve_to_addrs(host, &addresses)
            .build()
            .map_err(|_| Error::Transport)?;
        Ok((url, http))
    }

    pub(super) async fn fetch(
        &mut self,
        base: &str,
        path: &str,
        limit: usize,
    ) -> Result<Option<Vec<u8>>, Error> {
        let paired = self.alternate.is_some();
        let maximum = if paired {
            MIRROR_REQUESTS
        } else {
            MAX_REQUESTS
        };
        if self.requests >= maximum {
            return Err(Error::Limit);
        }
        self.requests += 1;
        let (kind, name) = path.split_once('/').ok_or(Error::Endpoint)?;
        if !matches!(kind, "metadata" | "targets")
            || matches!(name, "" | "." | "..")
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            return Err(Error::Endpoint);
        }
        let metadata = kind == "metadata";
        let cap = if metadata {
            limit.min(MAX_METADATA - self.metadata)
        } else {
            limit
        };
        if cap == 0 {
            return Err(Error::Limit);
        }
        if !self.switched && self.alternate.as_deref() == Some(base) {
            self.switched = true;
            self.connection = None;
            #[cfg(test)]
            {
                self.fixture = self.alternate_fixture.take();
            }
        }
        if self.connection.is_none() {
            self.connection = Some(self.connect(base).await?);
        }
        let (origin, http) = self.connection.as_ref().ok_or(Error::Transport)?;
        let url = origin.join(path).map_err(|_| Error::Endpoint)?;
        if origin.as_str() != base || url.as_str() != format!("{base}{path}") {
            return Err(Error::Endpoint);
        }
        let mut response = http
            .get(url)
            .header(header::ACCEPT_ENCODING, "identity")
            .send()
            .await
            .map_err(|error| classify(error, paired))?;
        let missing =
            response.status() == StatusCode::NOT_FOUND && metadata && name.ends_with(".root.json");
        let unavailable = paired
            && matches!(
                response.status(),
                StatusCode::BAD_GATEWAY
                    | StatusCode::SERVICE_UNAVAILABLE
                    | StatusCode::GATEWAY_TIMEOUT
            );
        if (!missing && !unavailable && response.status() != StatusCode::OK)
            || response.headers().contains_key(header::CONTENT_ENCODING)
            || response.headers().contains_key(header::CONTENT_RANGE)
        {
            return Err(Error::Response);
        }
        // A gateway status is retryable only with unambiguous framing.
        // The HTTP parser also accepts close-delimited transfer codings.
        if paired && let Some(coding) = response.headers().get(header::TRANSFER_ENCODING) {
            let headers = response.headers();
            if !coding.as_bytes().eq_ignore_ascii_case(b"chunked")
                || headers.get_all(header::TRANSFER_ENCODING).iter().count() != 1
                || headers.contains_key(header::CONTENT_LENGTH)
            {
                return Err(Error::Response);
            }
        }
        if response.content_length().is_some_and(|n| n > cap as u64) {
            return Err(Error::Limit);
        }
        if paired
            && !metadata
            && !unavailable
            && response.content_length().is_some_and(|n| n != cap as u64)
        {
            return Err(Error::Response);
        }
        let mut data = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|error| classify(error, paired))?
        {
            if chunk.len() > cap - data.len() {
                return Err(Error::Limit);
            }
            if metadata {
                // A timeout can drop this future mid-body. Charge each chunk
                // before that happens, including 404 and gateway bodies.
                self.metadata += chunk.len();
            }
            data.extend_from_slice(&chunk);
        }
        if unavailable {
            return Err(Error::Unavailable);
        }
        Ok((!missing).then_some(data))
    }
}

fn classify(error: reqwest::Error, paired: bool) -> Error {
    if paired {
        if error.is_timeout() {
            return Error::Unavailable;
        }
        if error.is_connect() {
            let mut cause = std::error::Error::source(&error);
            for _ in 0..8 {
                let Some(next) = cause else { break };
                if let Some(io) = next.downcast_ref::<std::io::Error>() {
                    if io.kind() == std::io::ErrorKind::ConnectionRefused {
                        return Error::Unavailable;
                    }
                    break;
                }
                cause = next.source();
            }
        }
    }
    Error::Transport
}

async fn resolve(host: &str, paired: bool) -> Result<Vec<SocketAddr>, Error> {
    // A blocked system resolver must not hold Tokio shutdown open. Query
    // an absolute name only, once, with no resolver search suffixes.
    let name = format!("{host}.");
    let (tx, rx) = oneshot::channel();
    std::thread::Builder::new()
        .spawn(move || {
            let result = (name.as_str(), 443)
                .to_socket_addrs()
                .map(|a| a.take(MAX_ADDRESSES + 1).collect::<Vec<_>>());
            let _ = tx.send(result);
        })
        .map_err(|_| Error::Resolution)?;
    let addresses = tokio::time::timeout(Duration::from_secs(5), rx)
        .await
        .map_err(|_| {
            if paired {
                Error::Unavailable
            } else {
                Error::Resolution
            }
        })?
        .map_err(|_| Error::Resolution)?
        .map_err(|error| {
            if paired
                && matches!(
                    error.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                )
            {
                Error::Unavailable
            } else {
                Error::Resolution
            }
        })?;
    validate_addresses(&addresses)?;
    Ok(addresses)
}

fn validate_addresses(addresses: &[SocketAddr]) -> Result<(), Error> {
    if addresses.is_empty()
        || addresses.len() > MAX_ADDRESSES
        || addresses.iter().any(|a| a.port() != 443 || !public(a.ip()))
    {
        return Err(Error::Resolution);
    }
    Ok(())
}

// Conservative subset of the public Internet. As in search_backend, reject
// special-use networks including translation and transition mechanisms.
fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            !(a == 0
                || a == 10
                || a == 127
                || a >= 224
                || (a == 100 && (64..=127).contains(&b))
                || (a == 169 && b == 254)
                || (a == 172 && (16..=31).contains(&b))
                || (a == 192
                    && (b == 168 || (b == 0 && matches!(c, 0 | 2)) || (b == 88 && c == 99)))
                || (a == 198 && (matches!(b, 18 | 19) || (b == 51 && c == 100)))
                || (a == 203 && b == 0 && c == 113))
        }
        IpAddr::V6(ip) => {
            let s = ip.segments();
            (s[0] & 0xe000) == 0x2000
                && s[0] != 0x2002
                && s[0] != 0x3ffe
                && !(s[0] == 0x2001 && (s[1] < 0x0200 || s[1] == 0x0db8))
                && !(s[0] == 0x3fff && (s[1] & 0xf000) == 0)
        }
    }
}

#[cfg(test)]
mod tests;
