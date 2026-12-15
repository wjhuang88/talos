//! Two real TLS endpoints. The only network permitted here is loopback.
use super::*;

const REGION: &str = "regional.example.org";
const GLOBAL: &str = "plugins.example.org";

fn pair(primary: &Server, other: &Server) -> Client {
    let mut client = primary.client();
    client.alternate_fixture = Some((other.address, other.ca.clone()));
    client
}

async fn run(
    req: &Download,
    client: Client,
    limits: ResolutionLimits,
    cancel: CancellationToken,
) -> Result<Value> {
    let req = req.clone();
    let report =
        tokio::task::spawn_blocking(move || req.retrieve(limits, cancel, client)).await??;
    report.ok_or_else(|| anyhow::anyhow!("missing paired report"))
}

async fn request(req: &Download, first: &Server, second: &Server) -> Result<Value> {
    run(
        req,
        pair(first, second),
        ResolutionLimits::default(),
        CancellationToken::new(),
    )
    .await
}

fn gateway() -> Vec<u8> {
    b"HTTP/1.1 503 Unavailable\r\nConnection: close\r\nContent-Length: 0\r\n\r\n".to_vec()
}

pub(super) async fn qualify(repos: &[(Files, String, [&str; 2]); 2], all: &Files) -> Result<()> {
    for (first, second, order) in [(GLOBAL, REGION, [0, 1]), (REGION, GLOBAL, [1, 0])] {
        let tmp = tempfile::tempdir()?;
        let root = private_root(&tmp)?;
        let original = all.clone();
        let primary = Server::at(first, move |p| response(&original, p)).await?;
        let copies = all.clone();
        let alternate = Server::at(second, move |p| response(&copies, p)).await?;
        let degraded = all.clone();
        let interrupted = Server::at(first, move |p| {
            if p.contains("/targets/") {
                gateway()
            } else {
                response(&degraded, p)
            }
        })
        .await?;
        let unavailable = Server::at(first, |_| gateway()).await?;
        for i in order.into_iter().chain(order) {
            let lang = ["rust", "python"][i];
            let id = format!("talos-language-{lang}");
            let other = root.join(format!("talos-language-{}", ["python", "rust"][i]));
            let original = snapshot(&other)?;
            let (files, pin, versions) = &repos[i];
            let dir = root.join(&id);
            let upgrade = dir.exists();
            let version = versions[usize::from(upgrade)];
            let mut req = args(lang, pin, &root, version)?;
            req.source = format!("https://{first}/{lang}");
            let mirror = format!("https://{second}/{lang}/");
            req.mirror = Some(mirror.clone());
            let before = snapshot(&root)?;
            let offer = request(&req, &primary, &alternate).await?;
            assert_eq!(offer["metadata_source"], format!("{}/", req.source));
            assert_eq!(offer["preview"]["mirror"]["source"], mirror);
            assert_eq!(offer["archive_verified"], false);
            let metadata = primary.take();
            assert_eq!(metadata.len(), 5);
            assert!(
                metadata
                    .iter()
                    .all(|(path, _)| path.starts_with(&format!("/{lang}/metadata/")))
            );
            assert!(alternate.take().is_empty());
            let fallback = request(&req, &unavailable, &alternate).await?;
            assert_eq!(fallback["metadata_source"], mirror);
            assert_eq!(fallback["approval_sha256"], offer["approval_sha256"]);
            assert_eq!(unavailable.take().len(), 1);
            assert_eq!(alternate.take(), metadata);
            assert_eq!(before, snapshot(&root)?);
            let target = offer["preview"]["download"]["file"]
                .as_str()
                .expect("target");
            let bytes = &files[target];
            req.approve = Some(hash(&repository::canonical(offer["preview"].clone())));
            let report = request(
                &req,
                if upgrade { &interrupted } else { &unavailable },
                &alternate,
            )
            .await?;
            assert_eq!(report["target_source"], mirror);
            assert_eq!(report["cache_reused"], false);
            assert_eq!(report["selected_inactive"], id);
            let target_path = format!("/{lang}/{target}");
            let twice = [metadata.as_slice(), metadata.as_slice()].concat();
            if upgrade {
                let mut expected = twice.clone();
                expected.push((target_path.clone(), 0));
                assert_eq!(interrupted.take(), expected);
            } else {
                assert_eq!(unavailable.take().len(), 1);
            }
            let mut served = if upgrade { metadata.clone() } else { twice };
            served.push((target_path, bytes.len()));
            assert_eq!(alternate.take(), served);
            let selection = dir.join("selection.json");
            let selected: Value = serde_json::from_slice(&fs::read(&selection)?)?;
            let installed = dir.join("versions").join(version);
            assert_eq!(selected["current"]["https_source"], mirror);
            assert_eq!(fs::read(installed.join("bundle.tbnd"))?, *bytes);
            assert_eq!(
                serde_json::from_slice::<Value>(&fs::read(installed.join("receipt.json"))?)?,
                selected["current"]
            );
            eprintln!(
                "mirror {lang} {version} via {second} {} bytes SHA-256 {}",
                bytes.len(),
                hash(bytes)
            );
            req.approve = None;
            let warm = request(&req, &primary, &alternate).await?;
            req.approve = Some(hash(&repository::canonical(warm["preview"].clone())));
            let reused = request(&req, &primary, &alternate).await?;
            assert!(reused["target_source"].is_null());
            assert_eq!(reused["cache_reused"], true);
            assert_eq!(
                serde_json::from_slice::<Value>(&fs::read(&selection)?)?,
                selected
            );
            assert_eq!(
                primary.take(),
                [
                    metadata.as_slice(),
                    metadata.as_slice(),
                    metadata.as_slice()
                ]
                .concat()
            );
            assert!(alternate.take().is_empty());
            if upgrade {
                let source = tmp.path().join(&id).join("metadata-only");
                fs::create_dir_all(source.join("metadata"))?;
                for (key, bytes) in files
                    .iter()
                    .filter(|(path, _)| path.starts_with("metadata/"))
                {
                    fs::write(source.join(key), bytes)?;
                }
                let source = source.canonicalize()?;
                let rollback = signed::Request {
                    root: &root,
                    id: &id,
                    pin,
                    source: &source,
                    action: signed::Action::Rollback,
                };
                let limits = ResolutionLimits::default();
                let approval = signed::preview(&rollback, limits, || false)?.approval_digest()?;
                signed::apply(&rollback, &approval, limits, || false)?;
                assert_discovery(&root, &id, versions[0])?;
                assert!(primary.take().is_empty() && alternate.take().is_empty());
            }
            assert_eq!(snapshot(&other)?, original);
        }
    }
    Ok(())
}

fn paired_request(tmp: &tempfile::TempDir, files: &Files) -> Result<Download> {
    let mut req = args(
        "rust",
        &hash(&files["metadata/1.root.json"]),
        &private_root(tmp)?,
        V1,
    )?;
    req.mirror = Some(format!("https://{REGION}/rust"));
    Ok(req)
}

async fn site(host: &'static str, files: &Files) -> Result<Server> {
    let files = files.clone();
    Server::at(host, move |path| {
        response(&files, path.strip_prefix("/rust/").expect("only rust"))
    })
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_confirmed_outages_reach_the_second_site() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let files = repository::create("rust", [V1, V2]);
    let req = paired_request(&tmp, &files)?;
    let alternate = site(REGION, &files).await?;
    for (status, headers, body) in [
        (503, "Content-Encoding: gzip", "encoded"),
        (503, "Transfer-Encoding: gzip", "encoded"),
        (
            503,
            "Transfer-Encoding: chunked\r\nContent-Length: 0",
            "0\r\n\r\n",
        ),
        (502, "Transfer-Encoding: gzip, chunked", "0\r\n\r\n"),
        (504, "Content-Length: 1\r\nContent-Length: 4", "test"),
        (502, "Content-Range: bytes 0-0/2", "x"),
        (504, "Content-Length: 2097152", "oversize"),
        (503, "Content-Length: 128", "cut"),
        (206, "Content-Length: 1", "x"),
        (200, "Content-Length: 3", "bad"),
        (302, "Location: https://regional.example.org/rust/", ""),
        (401, "Content-Length: 0", ""),
        (429, "Retry-After: 0", ""),
        (500, "Content-Length: 0", ""),
        (404, "Content-Length: 0", ""),
    ] {
        let server = Server::new(move |_| {
            format!("HTTP/1.1 {status} Error\r\nConnection: close\r\n{headers}\r\n\r\n{body}")
                .into_bytes()
        })
        .await?;
        request(&req, &server, &alternate)
            .await
            .expect_err("terminal error");
        assert_eq!(server.take().len(), 1);
        assert!(alternate.take().is_empty(), "{status} {headers}");
    }
    let wrong = site("wrong.example.org", &files).await?;
    let error = request(&req, &wrong, &alternate).await.expect_err("TLS");
    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Transport)
    ));
    assert!(wrong.take().is_empty() && alternate.take().is_empty());
    let first = site(GLOBAL, &files).await?;
    for mirror in [
        format!("{}/", req.source),
        "https://xn--a.org/rust/".to_owned(),
    ] {
        let invalid = Download {
            mirror: Some(mirror),
            ..req.clone()
        };
        let result = request(&invalid, &first, &alternate).await;
        assert!(first.take().is_empty() && alternate.take().is_empty());
        assert!(matches!(
            result.expect_err("invalid pair").downcast_ref::<Error>(),
            Some(Error::Endpoint)
        ));
    }
    for code in [502, 503, 504] {
        let server = Server::new(move |_| {
            format!("HTTP/1.1 {code} Outage\r\nConnection: close\r\nContent-Length: 0\r\n\r\n")
                .into_bytes()
        })
        .await?;
        let result = request(&req, &server, &alternate).await?;
        assert_eq!(result["metadata_source"], format!("https://{REGION}/rust/"));
        assert_eq!(alternate.take().len(), 5);
        assert_eq!(server.take().len(), 1);
    }
    // Hold the socket bound without listening so another test cannot
    // acquire the port before the refusal is observed.
    let socket = tokio::net::TcpSocket::new_v4()?;
    socket.bind("127.0.0.1:0".parse()?)?;
    let mut client = pair(&first, &alternate);
    client.fixture = Some((socket.local_addr()?, first.ca.clone()));
    let offer = run(
        &req,
        client,
        ResolutionLimits::default(),
        CancellationToken::new(),
    )
    .await?;
    assert_eq!(offer["metadata_source"], format!("https://{REGION}/rust/"));
    assert_eq!(alternate.take().len(), 5);
    assert!(!private_root(&tmp)?.exists());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn incomplete_reads_share_one_budget_and_never_resume_a_partial_file() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let files = repository::create("rust", [V1, V2]);
    let mut req = paired_request(&tmp, &files)?;
    let primary = site(GLOBAL, &files).await?;
    let alternate = site(REGION, &files).await?;
    let partial = Server::respond(
        GLOBAL,
        |_| b"HTTP/1.1 200 OK\r\nContent-Length: 64\r\n\r\nstall-for-test".to_vec(),
        Some("/rust/metadata/"),
    )
    .await?;
    let mut client = pair(&partial, &alternate);
    let other = format!("https://{REGION}/rust/");
    client.allow_mirror("https://plugins.example.org/rust/", &other)?;
    client.metadata = MAX_METADATA - 64;
    let fetch = client.fetch(
        "https://plugins.example.org/rust/",
        "metadata/1.root.json",
        1024,
    );
    assert!(
        tokio::time::timeout(Duration::from_secs(1), fetch)
            .await
            .is_err()
    );
    assert_eq!(client.metadata, MAX_METADATA - 64 + b"stall-for-test".len());
    assert!(matches!(
        client.fetch(&other, "metadata/1.root.json", 1024).await,
        Err(Error::Limit)
    ));
    assert_eq!(alternate.take().len(), 1);
    client.requests = MIRROR_REQUESTS;
    assert_eq!(MIRROR_REQUESTS, 206);
    assert!(matches!(
        client.fetch(&other, "targets/file.tbnd", 100).await,
        Err(Error::Limit)
    ));
    assert!(alternate.take().is_empty());
    let offer = request(&req, &primary, &alternate).await?;
    let name = offer["preview"]["download"]["file"]
        .as_str()
        .expect("target");
    let size = files[name].len();
    let copies = files.clone();
    let failed = Server::respond(
        GLOBAL,
        move |path| {
            if path.contains("/targets/") {
                format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\n\r\nstall-for-test")
                    .into_bytes()
            } else {
                response(&copies, path.strip_prefix("/rust/").expect("rust"))
            }
        },
        Some("/rust/targets/"),
    )
    .await?;
    req.approve = Some(hash(&repository::canonical(offer["preview"].clone())));
    let report = run(
        &req,
        pair(&failed, &alternate),
        ResolutionLimits {
            timeout: Duration::from_secs(8),
        },
        CancellationToken::new(),
    )
    .await?;
    assert_eq!(report["target_source"], other);
    let target = format!("/rust/{name}");
    assert_eq!(
        failed.take().last(),
        Some(&(target.clone(), b"stall-for-test".len()))
    );
    let requests = alternate.take();
    assert_eq!(requests.len(), 6);
    assert_eq!(requests.last(), Some(&(target, size)));
    assert_eq!(
        fs::read(
            private_root(&tmp)?
                .join("talos-language-rust/versions")
                .join(V1)
                .join("bundle.tbnd")
        )?,
        files[name]
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancellation_stops_both_routes_and_preserves_the_previous_selection() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let files = repository::create("rust", [V1, V2]);
    let mut req = paired_request(&tmp, &files)?;
    let first = site(GLOBAL, &files).await?;
    let alternate = site(REGION, &files).await?;
    let offer = request(&req, &first, &alternate).await?;
    req.approve = Some(hash(&repository::canonical(offer["preview"].clone())));
    let applied = request(&req, &first, &alternate).await?;
    assert_eq!(applied["target_source"], format!("{BASE}/rust/"));
    assert!(alternate.take().is_empty());
    let root = private_root(&tmp)?;
    let before = snapshot(&root)?;
    req.version = V2.to_owned();
    req.approve = None;
    let offer = request(&req, &first, &alternate).await?;
    req.approve = Some(hash(&repository::canonical(offer["preview"].clone())));
    for prefix in ["GET /rust/metadata/", "GET /rust/targets/"] {
        let copies = files.clone();
        let hung = Server::new(move |path| {
            if format!("GET {path}").starts_with(prefix) {
                return Vec::new();
            }
            response(&copies, path.strip_prefix("/rust/").expect("rust"))
        })
        .await?;
        let stop = CancellationToken::new();
        let token = stop.clone();
        let pending = req.clone();
        let client = pair(&hung, &alternate);
        let job =
            tokio::spawn(
                async move { run(&pending, client, ResolutionLimits::default(), token).await },
            );
        hung.wait_for(prefix).await?;
        stop.cancel();
        assert!(matches!(
            job.await?.expect_err("cancelled").downcast_ref::<Error>(),
            Some(Error::Cancelled)
        ));
        assert!(alternate.take().is_empty());
        assert_eq!(snapshot(&root)?, before);
    }
    request(&req, &first, &alternate).await?;
    assert_discovery(&root, "talos-language-rust", V2)?;
    Ok(())
}
