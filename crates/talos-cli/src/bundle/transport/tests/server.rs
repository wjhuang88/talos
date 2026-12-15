use super::*;
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use std::sync::{Arc, Mutex};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};
use tokio_rustls::{
    TlsAcceptor,
    rustls::{self, ServerConfig, pki_types::PrivatePkcs8KeyDer},
};

type Log = Arc<Mutex<Vec<(String, usize)>>>;
pub(super) struct Server {
    pub(super) address: SocketAddr,
    pub(super) ca: reqwest::Certificate,
    host: &'static str,
    requests: Log,
    task: JoinHandle<()>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub(super) fn ok(body: &[u8]) -> Vec<u8> {
    let mut raw = format!(
        "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )
    .into_bytes();
    raw.extend_from_slice(body);
    raw
}

pub(super) fn response(files: &Files, path: &str) -> Vec<u8> {
    if let Some(data) = files.get(path) {
        return ok(data);
    }
    b"HTTP/1.1 404 Not Found\r\nConnection: close\r\nContent-Length: 0\r\n\r\n".to_vec()
}

impl Server {
    pub(super) async fn new(reply: impl Fn(&str) -> Vec<u8> + Send + 'static) -> Result<Self> {
        Self::at("plugins.example.org", reply).await
    }

    pub(super) async fn at(
        host: &'static str,
        reply: impl Fn(&str) -> Vec<u8> + Send + 'static,
    ) -> Result<Self> {
        Self::respond(host, reply, None).await
    }

    pub(super) async fn respond(
        host: &'static str,
        reply: impl Fn(&str) -> Vec<u8> + Send + 'static,
        stall_path: Option<&'static str>,
    ) -> Result<Self> {
        let mut ca = CertificateParams::default();
        ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let ca_key = KeyPair::generate()?;
        let cert = ca.self_signed(&ca_key)?;
        let key = KeyPair::generate()?;
        let params = CertificateParams::new(vec![host.to_string()])?;
        let leaf = params.signed_by(&key, &Issuer::from_params(&ca, &ca_key))?;
        let provider = rustls::crypto::aws_lc_rs::default_provider();
        let config = ServerConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()?
            .with_no_client_auth()
            .with_single_cert(
                vec![leaf.der().clone()],
                PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
            )?;
        let acceptor = TlsAcceptor::from(Arc::new(config));
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let requests = Log::default();
        let log = requests.clone();
        let task = tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let Ok(mut stream) = acceptor.accept(socket).await else {
                    continue;
                };
                let mut buf = [0; 4096];
                let mut n = 0;
                while n < buf.len() && !buf[..n].ends_with(b"\r\n\r\n") {
                    let Ok(count) = stream.read(&mut buf[n..]).await else {
                        break;
                    };
                    if count == 0 {
                        break;
                    }
                    n += count;
                }
                let raw = String::from_utf8_lossy(&buf[..n]);
                let path = raw.split_whitespace().nth(1).unwrap_or_default();
                let stall = stall_path.is_some_and(|prefix| path.starts_with(prefix));
                let data = reply(path);
                let body = data
                    .windows(4)
                    .position(|w| w == b"\r\n\r\n")
                    .map_or(0, |off| data.len() - off - 4);
                log.lock().expect("log").push((raw.into_owned(), body));
                if data.is_empty() {
                    std::future::pending::<()>().await;
                }
                let _ = stream.write_all(&data).await;
                if stall {
                    std::future::pending::<()>().await;
                }
                let _ = stream.shutdown().await;
            }
        });
        Ok(Self {
            address,
            host,
            ca: reqwest::Certificate::from_der(cert.der())?,
            requests,
            task,
        })
    }

    pub(super) fn client(&self) -> Client {
        Client {
            fixture: Some((self.address, self.ca.clone())),
            ..Client::default()
        }
    }

    pub(super) fn take(&self) -> Vec<(String, usize)> {
        std::mem::take(&mut *self.requests.lock().expect("log"))
            .into_iter()
            .map(|(raw, bytes)| {
                let mut lines = raw.lines();
                let req = lines.next().expect("request");
                assert!(req.starts_with("GET /") && req.ends_with(" HTTP/1.1"));
                for line in lines.filter(|l| !l.is_empty()) {
                    assert!(
                        line.eq_ignore_ascii_case(&format!("host: {}", self.host))
                            || matches!(
                                line.to_ascii_lowercase().as_str(),
                                "accept: */*" | "accept-encoding: identity" | "connection: close"
                            ),
                        "unexpected header {line}"
                    );
                }
                (
                    req.split_whitespace()
                        .nth(1)
                        .expect("request path")
                        .to_owned(),
                    bytes,
                )
            })
            .collect()
    }

    pub(super) async fn wait_for(&self, prefix: &str) -> Result<()> {
        tokio::time::timeout(Duration::from_secs(5), async {
            while !self
                .requests
                .lock()
                .expect("log")
                .iter()
                .any(|(req, _)| req.starts_with(prefix))
            {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await?;
        Ok(())
    }
}
