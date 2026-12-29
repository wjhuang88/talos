use super::*;

const BASE_PATH: &str =
    "/wjhuang88/talos-plugins/releases/download/bundle-talos-language-rust-v0.3.0/";

#[tokio::test]
async fn github_uses_exact_flat_names() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = private_root(&tmp)?;
    let files = repository::create("rust", [V1, V2]);
    let pin = hash(&files["metadata/1.root.json"]);
    let mut req = args("rust", &pin, &root, V1)?;
    req.source = "github".to_owned();
    let server = Server::at("github.com", move |path| {
        let flat = path.strip_prefix(BASE_PATH).unwrap_or_default();
        response(&files, &format!("metadata/{flat}"))
    })
    .await?;
    let offer = invoke(&req, &server).await?.expect("read-only offer");
    assert_eq!(
        offer["preview"]["source"],
        format!("https://github.com{BASE_PATH}")
    );
    assert!(!root.exists());
    assert_eq!(
        server
            .take()
            .into_iter()
            .map(|(p, _)| p)
            .collect::<Vec<_>>(),
        [
            "1.root.json",
            "2.root.json",
            "timestamp.json",
            "1.snapshot.json",
            "1.targets.json"
        ]
        .map(|name| format!("{BASE_PATH}{name}"))
    );
    Ok(())
}

const CDN: &str = "release-assets.githubusercontent.com";
const ASSET: &str =
    "/github-production-release-asset/1492908369/f394efc2-36b7-4ac7-9201-267bdb5aa174";
const PRIVATE: &str = "sig=fixture-only%2Fprivate%3D";

fn redirect(location: &str) -> Vec<u8> {
    format!("HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").into_bytes()
}

fn pair(repo: &Server, cdn: &Server) -> Client {
    let mut client = repo.client();
    client.alternate_fixture = Some((cdn.address, cdn.ca.clone()));
    client
}

async fn request(req: &Download, repo: &Server, cdn: &Server) -> Result<Option<Value>> {
    let client = pair(repo, cdn);
    let req = req.clone();
    tokio::task::spawn_blocking(move || {
        req.retrieve(
            ResolutionLimits::default(),
            CancellationToken::new(),
            client,
        )
    })
    .await?
}

async fn refresh(
    req: &Download,
    release: &str,
    approval: Option<&str>,
    repo: &Server,
    cdn: &Server,
) -> Result<Value> {
    let root = req.root.as_ref().expect("private test root");
    let mut args = vec![
        "talos",
        "bundle",
        "refresh",
        req.language.name(),
        "--source",
        "github",
        "--release",
        release,
        "--root",
        root.to_str().expect("path"),
        "--root-sha256",
        &req.root_sha256,
    ];
    if let Some(digest) = approval {
        args.extend(["--approve", digest]);
    }
    let Some(crate::TalosCommand::Bundle {
        command: BundleCommand::Refresh(args),
    }) = crate::Cli::try_parse_from(args)?.command
    else {
        anyhow::bail!("CLI route")
    };
    let client = pair(repo, cdn);
    tokio::task::spawn_blocking(move || {
        args.retrieve(
            ResolutionLimits::default(),
            CancellationToken::new(),
            client,
        )
    })
    .await?
}

async fn release_assets(files: &Files) -> Result<Server> {
    let flat: Files = files
        .iter()
        .map(|(key, data)| {
            let name = key.split_once('/').expect("repository file").1;
            (format!("{ASSET}?{PRIVATE}&name={name}"), data.clone())
        })
        .collect();
    Server::at(CDN, move |p| response(&flat, p)).await
}

async fn release_server(prefix: &str) -> Result<Server> {
    let expected = prefix.to_owned();
    Server::at("github.com", move |p| {
        let name = p.strip_prefix(&expected).expect("exact tag");
        if name == "2.root.json" {
            return response(&Files::new(), p);
        }
        redirect(&format!("https://{CDN}{ASSET}?{PRIVATE}&name={name}"))
    })
    .await
}

fn check_paths(repo: &Server, cdn: &Server, prefix: &str, rounds: usize, payload: Option<&str>) {
    let roles = [
        "1.root.json",
        "2.root.json",
        "timestamp.json",
        "1.snapshot.json",
        "1.targets.json",
    ];

    let mut names = roles.repeat(rounds);
    if let Some(name) = payload {
        names.push(name);
    }
    let paths = |s: &Server| s.take().into_iter().map(|x| x.0).collect::<Vec<_>>();
    assert_eq!(
        paths(repo),
        names
            .iter()
            .map(|f| format!("{prefix}{f}"))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        paths(cdn),
        names
            .iter()
            .filter(|f| **f != "2.root.json")
            .map(|f| format!("{ASSET}?{PRIVATE}&name={f}"))
            .collect::<Vec<_>>()
    );
}

async fn qualify_snapshot(
    lang: &str,
    files: &Files,
    pin: &str,
    [version, release]: [&str; 2],
    cdn: &Server,
) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = private_root(&tmp)?;
    let id = format!("talos-language-{lang}");
    let cli = crate::Cli::try_parse_from([
        "talos",
        "bundle",
        "download",
        lang,
        "--source",
        "github",
        "--release",
        release,
        "--version",
        version,
        "--root-sha256",
        pin,
        "--root",
        root.to_str().expect("test path"),
    ])?;
    let Some(crate::TalosCommand::Bundle {
        command: BundleCommand::Download(mut req),
    }) = cli.command
    else {
        anyhow::bail!("download route")
    };
    let tag = format!("/wjhuang88/talos-plugins/releases/download/bundle-{id}-v{release}/");
    let other = tag.replace(release, "0.3.2");
    let stable = format!("https://github.com{tag}");

    let repo = release_server(&tag).await?;
    let alternate = release_server(&other).await?;
    let offer = request(&req, &repo, cdn).await?.expect("preview");
    check_paths(&repo, cdn, &tag, 1, None);
    assert_eq!(offer["preview"]["source"], stable);
    let logical = offer["preview"]["download"]["file"]
        .as_str()
        .expect("target");
    let name = logical.strip_prefix("targets/").expect("target path");
    let data = &files[logical];
    assert_eq!(name, format!("{}.{id}-{version}-portable.tbnd", hash(data)));
    assert!(!offer.to_string().contains(PRIVATE));
    req.approve = Some(hash(&repository::canonical(offer["preview"].clone())));
    for (changed, origin, prefix) in [
        (
            Download {
                release: Some("0.3.2".into()),
                ..req.clone()
            },
            &alternate,
            &other,
        ),
        (
            Download {
                version: release.into(),
                ..req.clone()
            },
            &repo,
            &tag,
        ),
        (
            Download {
                root: Some(root.with_file_name("alternate")),
                ..req.clone()
            },
            &repo,
            &tag,
        ),
    ] {
        let error = request(&changed, origin, cdn)
            .await
            .expect_err("stale consent");
        assert!(matches!(
            error.downcast_ref::<Error>(),
            Some(Error::Consent)
        ));
        check_paths(origin, cdn, prefix, 1, None);
    }
    assert!(!root.exists() && !root.with_file_name("alternate").exists());
    assert!(request(&req, &repo, cdn).await?.is_none());
    check_paths(&repo, cdn, &tag, 2, Some(name));
    assert_discovery(&root, &id, version)?;
    let dir = root.join(&id);
    let stored = dir.join("versions").join(version);
    let receipt = fs::read(stored.join("receipt.json"))?;
    assert_eq!(
        serde_json::from_slice::<Value>(&receipt)?["https_source"],
        stable
    );
    assert_eq!(fs::read(stored.join("bundle.tbnd"))?, *data);

    req.release = Some("0.3.2".into());
    req.approve = None;
    let warm = request(&req, &alternate, cdn).await?.expect("warm preview");
    assert_eq!(
        warm["preview"]["source"],
        format!("https://github.com{other}")
    );
    req.approve = Some(hash(&repository::canonical(warm["preview"].clone())));
    assert!(request(&req, &alternate, cdn).await?.is_none());
    check_paths(&alternate, cdn, &other, 3, None);
    // The approved selection follows the new index. The first receipt stays immutable.
    let selection: Value = serde_json::from_slice(&fs::read(dir.join("selection.json"))?)?;
    assert_eq!(
        selection["current"]["https_source"],
        warm["preview"]["source"]
    );
    assert_eq!(fs::read(stored.join("receipt.json"))?, receipt);
    assert_eq!(fs::read(stored.join("bundle.tbnd"))?, *data);
    assert_discovery(&root, &id, version)?;
    eprintln!(
        "GitHub {id} snapshot {release}, package {version} SHA-256 {}",
        hash(data)
    );
    Ok(())
}

#[tokio::test]
async fn snapshot_requires_the_exact_signed_target() -> Result<()> {
    for lang in ["rust", "python"] {
        for files in [repository::create(lang, [V1]), repository::create(lang, [])] {
            let tmp = tempfile::tempdir()?;
            let root = private_root(&tmp)?;
            let pin = hash(&files["metadata/1.root.json"]);
            let mut req = args(lang, &pin, &root, V2)?;
            req.source = "github".into();
            req.release = Some("0.3.2".into());
            let prefix = format!(
                "/wjhuang88/talos-plugins/releases/download/bundle-talos-language-{lang}-v0.3.2/"
            );
            let repo = release_server(&prefix).await?;
            let cdn = release_assets(&files).await?;
            let offer = request(&req, &repo, &cdn).await?.expect("blocked preview");
            assert_eq!(offer["preview"]["blocked"], Error::Ineligible.to_string());
            assert_eq!(offer["preview"]["proposed_selection"], Value::Null);
            assert!(!root.exists());
            req.approve = Some(hash(&repository::canonical(offer["preview"].clone())));
            let error = request(&req, &repo, &cdn)
                .await
                .expect_err("unavailable target");
            assert!(matches!(
                error.downcast_ref::<Error>(),
                Some(Error::Ineligible)
            ));
            check_paths(&repo, &cdn, &prefix, 3, None);
            let dir = root.join(format!("talos-language-{lang}"));
            assert!(dir.join("trust.json").is_file());
            assert!(!dir.join("selection.json").exists() && !dir.join("versions").exists());

            if files.keys().any(|path| path.starts_with("targets/")) {
                qualify_snapshot(lang, &files, &pin, [V1, V2], &cdn).await?;
            }
        }
    }
    Ok(())
}

// Reuse the same signed inputs as ordinary HTTPS, including real CI downloads.
pub(super) async fn qualify(repos: &[(Files, String, [&str; 2]); 2]) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = private_root(&tmp)?;
    for (lang, (files, pin, versions)) in ["rust", "python"].into_iter().zip(repos) {
        let id = format!("talos-language-{lang}");
        let cdn = release_assets(files).await?;
        qualify_snapshot(lang, files, pin, *versions, &cdn).await?;
        for version in *versions {
            let prefix =
                format!("/wjhuang88/talos-plugins/releases/download/bundle-{id}-v{version}/");
            let base = format!("https://github.com{prefix}");
            let repo = release_server(&prefix).await?;
            let mut req = args(lang, pin, &root, version)?;
            req.source = "github".into();
            let before = snapshot(&root)?;
            let offer = request(&req, &repo, &cdn).await?.expect("preview");
            assert_eq!(snapshot(&root)?, before);
            assert_eq!(offer["preview"]["source"], base);
            assert!(!offer.to_string().contains(PRIVATE));
            let logical = offer["preview"]["download"]["file"]
                .as_str()
                .expect("target");
            let data = &files[logical];
            let name = logical.strip_prefix("targets/").expect("target path");
            assert_eq!(name, format!("{}.{id}-{version}-portable.tbnd", hash(data)));
            let check_requests = |rounds, payload: bool| {
                check_paths(&repo, &cdn, &prefix, rounds, payload.then_some(name))
            };
            check_requests(1, false);
            req.source = base.clone();
            req.approve = Some(hash(&repository::canonical(offer["preview"].clone())));
            assert_eq!(req.approve.as_deref(), offer["approval_sha256"].as_str());
            assert!(request(&req, &repo, &cdn).await?.is_none());
            check_requests(2, true);
            let dir = root.join(&id);
            assert_eq!(
                fs::read(dir.join("versions").join(version).join("bundle.tbnd"))?,
                *data
            );
            let selection: Value = serde_json::from_slice(&fs::read(dir.join("selection.json"))?)?;
            assert_eq!(selection["current"]["https_source"], base);
            assert_eq!(
                selection["current"]["release"]["hashes"]["sha256"],
                hash(data)
            );
            assert_discovery(&root, &id, version)?;
            for path in snapshot(&root)?.keys() {
                let bytes = fs::read(path)?;
                assert!(
                    !bytes
                        .windows(PRIVATE.len())
                        .any(|w| w == PRIVATE.as_bytes())
                );
            }
            req.approve = None;
            let warm = request(&req, &repo, &cdn).await?.expect("warm");
            req.approve = Some(warm["approval_sha256"].as_str().expect("approval").into());
            assert!(request(&req, &repo, &cdn).await?.is_none());
            check_requests(3, false);
            let installed = snapshot(&root)?;
            let renewal = refresh(&req, version, None, &repo, &cdn).await?;
            check_requests(1, false);
            assert_eq!(renewal["preview"]["operation"], "refresh");
            assert_eq!(renewal["preview"]["source"], base);
            assert_eq!(renewal["preview"]["eligibility"], "eligible");
            assert!(!renewal.to_string().contains(PRIVATE));
            let digest = hash(&repository::canonical(renewal["preview"].clone()));
            assert_eq!(renewal["approval_sha256"], digest);
            assert_eq!(snapshot(&root)?, installed);
            let result = refresh(&req, version, Some(&digest), &repo, &cdn).await?;
            check_requests(2, false);
            assert_eq!(result["refreshed"], renewal["preview"]);
            assert_eq!(snapshot(&root)?, installed);
            eprintln!(
                "GitHub {id} {version} SHA-256 {}. Cold 5+4, approved 11+9, warm 15+12",
                hash(data)
            );
        }
    }
    Ok(())
}

fn release_client(first: &Server, second: &Server) -> Result<(Client, String)> {
    let mut client = pair(first, second);
    let base = format!("https://github.com{BASE_PATH}");
    client.configure((&base, None), Language::Rust, V1)?;
    Ok((client, base))
}

#[tokio::test]
async fn malformed_release_or_mirror_fails_before_contact() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = private_root(&tmp)?;
    let server = Server::at("github.com", |_| server::ok(b"x")).await?;
    let url = format!("https://github.com{BASE_PATH}");
    let mut req = args("rust", &"1".repeat(64), &root, V1)?;
    for bad in [
        url.replace("rust", "python"),
        url.replace(V1, V2),
        url.replace("wjhuang88", "other"),
        url.replace("talos-plugins", "talos"),
        url.replace("download/", "latest/download/"),
        format!("{url}metadata/"),
        format!("{url}?q=x"),
        "https://github.com/".into(),
    ] {
        req.source = bad;
        assert!(invoke(&req, &server).await.is_err());
    }
    for (source, mirror) in [("github", BASE), (url.as_str(), BASE), (BASE, url.as_str())] {
        req.source = source.into();
        req.mirror = Some(mirror.into());
        assert!(invoke(&req, &server).await.is_err());
    }
    req.mirror = None;
    req.source = "github".into();
    for version in [
        "0.03.0",
        "latest",
        "..",
        "0.3.0/other",
        "18446744073709551616.1.1",
    ] {
        req.version = version.into();
        assert!(invoke(&req, &server).await.is_err());
        req.release = Some(V2.into());
        assert!(invoke(&req, &server).await.is_err());
        req.version = V1.into();
        req.release = Some(version.into());
        assert!(invoke(&req, &server).await.is_err());
        req.release = None;
    }
    req.release = Some(V2.into());
    for source in [BASE, url.as_str()] {
        req.source = source.into();
        assert!(invoke(&req, &server).await.is_err());
    }
    req.source = "github".into();
    req.mirror = Some(BASE.into());
    assert!(invoke(&req, &server).await.is_err());
    assert!(server.take().is_empty());
    assert!(!root.exists());
    Ok(())
}

#[tokio::test]
async fn only_one_exact_release_hop_with_no_other_origin_contact() -> Result<()> {
    let good = format!("https://{CDN}{ASSET}?{PRIVATE}");
    let other = Server::at(CDN, |_| server::ok(b"xx")).await?;
    for bad in [
        good.replace("https:", "http:"),
        good.replace(CDN, "127.0.0.1"),
        good.replace(CDN, &format!("user@{CDN}")),
        good.replace(CDN, &format!("{CDN}:443")),
        good.replace(CDN, &format!("{CDN}.example.org")),
        good.replace("1492908369", "1234"),
        good.replace("/1492908369/", "/foo/../1492908369/"),
        good.replace("/1492908369/", "/%2e%2e/1492908369/"),
        format!("{good}#fragment"),
        format!("{good}%"),
        format!("{good}%Z0"),
        format!("{good}%A"),
        format!("{good}\r\nLocation: {good}"),
        format!("{good}\r\nContent-Encoding: identity"),
        format!("{good}\r\nContent-Length: 1"),
        format!("{good}{}", "a".repeat(4096)),
        format!("https://{CDN}{ASSET}"),
        format!("{ASSET}?{PRIVATE}"),
    ] {
        let repo = Server::at("github.com", move |_| redirect(&bad)).await?;
        let (mut client, base) = release_client(&repo, &other)?;
        let error = client
            .fetch(&base, "metadata/1.root.json", 1024)
            .await
            .expect_err("unexpected redirect");
        assert!(!format!("{error:?} {error}").contains(PRIVATE));
        assert_eq!(repo.take().len(), 1);
        assert!(other.take().is_empty());
        assert!(client.assets.is_none());
    }
    let repo = Server::at("github.com", move |_| redirect(&good)).await?;
    for reply in [
        redirect(&format!("https://{CDN}{ASSET}?{PRIVATE}")),
        response(&Files::new(), "/missing"),
        server::ok(&[0; 17]),
        b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: 0\r\n\r\n".to_vec(),
        b"HTTP/1.1 206 Partial Content\r\nContent-Length: 1\r\n\r\na".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\nContent-Length: 1\r\n\r\na".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 1, 1\r\n\r\na".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\nTransfer-Encoding: chunked\r\n\r\n1\r\na\r\n0\r\n\r\n".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\na".to_vec(),
    ] {
        let cdn = Server::at(CDN, move |_| reply.clone()).await?;
        let (mut client, base) = release_client(&repo, &cdn)?;
        let failure = client
            .fetch(&base, "metadata/2.root.json", 16)
            .await
            .expect_err("asset failure");
        assert!(!format!("{failure:?} {failure}").contains(PRIVATE));
        assert_eq!(repo.take().len(), 1);
        assert_eq!(cdn.take().len(), 1);
    }
    let bad_cert = Server::at("untrusted.example.org", |_| server::ok(b"x")).await?;
    let (mut client, base) = release_client(&repo, &bad_cert)?;
    assert!(matches!(
        client.fetch(&base, "metadata/1.root.json", 10).await,
        Err(Error::Transport)
    ));
    assert!(bad_cert.take().is_empty());
    Ok(())
}

#[tokio::test]
async fn failed_release_upgrade_preserves_installed_bytes_and_consent() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = private_root(&tmp)?;
    let files = repository::create("rust", [V1, V2]);
    let pin = hash(&files["metadata/1.root.json"]);
    let mut req = args("rust", &"0".repeat(64), &root, V1)?;
    req.source = "github".into();
    let mut changed = files
        .iter()
        .find(|(k, _)| k.ends_with("-0.3.1-portable.tbnd"))
        .expect("upgrade")
        .1
        .clone();
    changed[0] ^= 1;
    let cdn = Server::at(CDN, move |_| server::ok(&changed)).await?;
    let repo = Server::at("github.com", move |path| {
        let name = path.rsplit('/').next().expect("flat name");
        if name.ends_with("-0.3.1-portable.tbnd") {
            return redirect(&format!("https://{CDN}{ASSET}?{PRIVATE}"));
        }
        let kind = if name.ends_with(".tbnd") {
            "targets"
        } else {
            "metadata"
        };
        response(&files, &format!("{kind}/{name}"))
    })
    .await?;
    let err = request(&req, &repo, &cdn)
        .await
        .expect_err("wrong initial pin");
    assert!(matches!(err.downcast_ref::<Error>(), Some(Error::Pin)));
    assert!(!root.exists());
    req.root_sha256 = pin;
    let offer = request(&req, &repo, &cdn).await?.expect("original");
    req.approve = Some(offer["approval_sha256"].as_str().expect("approval").into());
    assert!(request(&req, &repo, &cdn).await?.is_none());
    let before = snapshot(&root)?;
    req.version = V2.into();
    let stale = request(&req, &repo, &cdn).await.expect_err("old approval");
    assert!(matches!(
        stale.downcast_ref::<Error>(),
        Some(Error::Consent)
    ));
    assert!(cdn.take().is_empty());
    req.approve = None;
    let upgrade = request(&req, &repo, &cdn).await?.expect("upgrade");
    req.approve = Some(
        upgrade["approval_sha256"]
            .as_str()
            .expect("approval")
            .into(),
    );
    let err = request(&req, &repo, &cdn).await.expect_err("changed bytes");
    assert!(matches!(
        err.downcast_ref::<Error>(),
        Some(Error::Integrity)
    ));
    assert!(!format!("{err:?}").contains(PRIVATE));
    assert_eq!(cdn.take().len(), 1);
    assert_eq!(snapshot(&root)?, before);
    assert_discovery(&root, "talos-language-rust", V1)
}

#[tokio::test]
async fn release_hop_shares_budget_and_cannot_restart_the_deadline() -> Result<()> {
    let repo = Server::at("github.com", |_| {
        redirect(&format!("https://{CDN}{ASSET}?{PRIVATE}"))
    })
    .await?;
    let cdn = Server::at(CDN, |_| server::ok(b"xx")).await?;
    let (mut client, base) = release_client(&repo, &cdn)?;
    client.metadata = MAX_METADATA - 2;
    client.requests = MAX_REQUESTS - 1;
    let path = "metadata/1.root.json";
    assert_eq!(
        client.fetch(&base, path, 16).await?.as_deref(),
        Some(b"xx".as_slice())
    );
    assert_eq!(client.metadata, MAX_METADATA);
    assert!(matches!(
        client.fetch(&base, path, 16).await,
        Err(Error::Limit)
    ));
    assert_eq!(repo.take().len(), 1);
    assert_eq!(cdn.take().len(), 1);

    let cdn = Server::at(CDN, |_| Vec::new()).await?;
    let (mut client, base) = release_client(&repo, &cdn)?;
    let task = tokio::task::spawn_blocking(move || {
        let cancellation = CancellationToken::new();
        let deadline = tokio::time::Instant::now() + Duration::from_secs(1);
        let mut fetch = crate::bundle::requests(&mut client, &base, false, &cancellation, deadline);
        fetch(&base, path, 16)
    });
    let result = tokio::time::timeout(Duration::from_secs(5), task).await??;
    assert!(matches!(result, Err(Error::Cancelled)));
    assert_eq!(repo.take().len(), 1);
    assert_eq!(cdn.take().len(), 1);
    Ok(())
}

#[tokio::test]
async fn cancellation_at_release_asset_never_writes() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = private_root(&tmp)?;
    let repo = Server::at("github.com", |_| {
        redirect(&format!("https://{CDN}{ASSET}?{PRIVATE}"))
    })
    .await?;
    let cdn = Server::at(CDN, |_| Vec::new()).await?;
    let client = pair(&repo, &cdn);
    let mut req = args("rust", &"1".repeat(64), &root, V1)?;
    req.source = "github".into();
    let cancel = CancellationToken::new();
    let stop = cancel.clone();
    let task = tokio::task::spawn_blocking(move || {
        req.retrieve(ResolutionLimits::default(), stop, client)
    });
    cdn.wait_for("GET /github-production-release-asset/")
        .await?;
    cancel.cancel();
    let err = tokio::time::timeout(Duration::from_secs(5), task)
        .await??
        .expect_err("cancelled");
    assert!(matches!(
        err.downcast_ref::<Error>(),
        Some(Error::Cancelled)
    ));
    assert_eq!(repo.take().len(), 1);
    assert_eq!(cdn.take().len(), 1);
    assert!(!root.exists());
    Ok(())
}

#[tokio::test]
async fn direct_add_requests_only_the_selected_asset_and_refuses_bad_responses() -> Result<()> {
    use crate::bundle::direct;
    use talos_plugin::signed::download::DirectLanguage as Language;
    let tmp = tempfile::tempdir()?;
    let dir = private_root(&tmp)?.with_file_name("release-languages");
    fs::create_dir(&dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for part in [tmp.path(), &dir] {
            fs::set_permissions(part, fs::Permissions::from_mode(0o700))?;
        }
    }
    for (language, name, size) in [
        (
            Language::Rust,
            "e92bb289b152ca83adb4cc36d50564aacb7f1a882fcd257b0252679dc6050d47.talos-language-rust-0.3.2-portable.tbnd",
            535_922,
        ),
        (
            Language::Python,
            "8c92eaaaf6636b1a3062709af1c82d11f43a0ae9bfa1be334837523bf7189933.talos-language-python-0.3.2-portable.tbnd",
            430_942,
        ),
        (
            Language::Go,
            "da56be8159a8bdb2d9bc273544754336ab37d5d48685703b75f3e3f08c78b4f2.talos-language-go-0.1.0-portable.tbnd",
            390_781,
        ),
    ] {
        let file = dir.join(format!("{}.tbnd", language.name()));
        let original = language_file(language.name(), V1);
        let temp = tempfile::NamedTempFile::new_in(&dir)?;
        fs::write(temp.path(), &original)?;
        temp.persist(&file)?;
        let tag = BASE_PATH.replace("rust", language.name()).replace(
            V1,
            if language == Language::Go {
                "0.1.0"
            } else {
                "0.3.2"
            },
        );
        for data in [
            None,
            Some(vec![0; size - 1]),
            Some(vec![0; size]),
            Some(vec![0; size + 1]),
        ] {
            let files = data.map_or_else(Files::new, |body| {
                Files::from([(format!("targets/{name}"), body)])
            });
            let repo = release_server(&tag).await?;
            let cdn = release_assets(&files).await?;
            let client = pair(&repo, &cdn);
            let dest = dir.clone();
            let result = tokio::task::spawn_blocking(move || {
                direct::add(
                    &dest,
                    language,
                    client,
                    &CancellationToken::new(),
                    || Ok(()),
                )
            })
            .await?;
            let err = format!("{:#}", result.expect_err("must not switch"));
            assert!(!err.contains(PRIVATE) && !err.contains(CDN));
            check_paths(&repo, &cdn, &tag, 0, Some(name));
            assert_eq!(fs::read(&file)?, original);
        }
    }
    assert!(!dir.with_file_name("bundles").exists());
    Ok(())
}

#[cfg(all(
    target_os = "linux",
    any(
        all(target_env = "gnu", target_arch = "x86_64"),
        all(
            target_env = "musl",
            any(target_arch = "x86_64", target_arch = "aarch64")
        )
    )
))]
mod computer {
    use super::*;
    use crate::bundle::computer::current;

    fn expected_path() -> String {
        let target = talos_plugin::archive::computer_target().expect("qualified host");
        let suffix = if cfg!(target_env = "musl") {
            "-linux-musl"
        } else {
            ""
        };
        format!(
            "/wjhuang88/talos-plugins/releases/download/bundle-talos-computer-v0.1.0{suffix}/talos-computer-0.1.0-{target}.tbnd"
        )
    }

    #[tokio::test]
    async fn rejects_bad_asset_before_publication_and_never_switches_origin() -> Result<()> {
        let release = current().expect("qualified host");
        for message in [
            server::ok(&vec![0; release.size]),
            server::ok(&vec![0; release.size + 1]),
            server::ok(&[0]),
            response(&Files::new(), &expected_path()),
            redirect("https://example.org/asset"),
            redirect(&format!(
                "https://{CDN}/github-production-release-asset/1/test?{PRIVATE}"
            )),
        ] {
            let tmp = tempfile::tempdir()?;
            let root = tmp.path();
            let repo = Server::at("github.com", move |_| message.clone()).await?;
            let cdn = Server::at(CDN, |_| server::ok(&[])).await?;
            assert!(release.cached(root)?.is_none());
            let error = release
                .download(root, pair(&repo, &cdn), CancellationToken::new())
                .await
                .unwrap_err();
            assert!(!format!("{error:#}").contains(PRIVATE));
            assert_eq!(
                repo.take().iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
                [expected_path()]
            );
            assert!(cdn.take().is_empty());
            assert!(release.cached(root)?.is_none());
            assert!(fs::read_dir(root)?.next().is_none());
        }
        Ok(())
    }

    #[tokio::test]
    async fn cancelling_a_stalled_release_asset_leaves_no_cache_entry() -> Result<()> {
        let release = current().expect("qualified host");
        let tmp = tempfile::tempdir()?;
        let repo = Server::at("github.com", |_| {
            redirect(&format!("https://{CDN}{ASSET}?{PRIVATE}"))
        })
        .await?;
        let cdn = Server::at(CDN, |_| Vec::new()).await?;
        let cancel = CancellationToken::new();
        let pending = release.download(tmp.path(), pair(&repo, &cdn), cancel.clone());
        let (result, stopped) = tokio::time::timeout(Duration::from_secs(10), async {
            tokio::join!(pending, async {
                cdn.wait_for("GET /github-production-release-asset/")
                    .await?;
                cancel.cancel();
                Ok::<_, anyhow::Error>(())
            })
        })
        .await?;
        stopped?;
        assert_eq!(result.expect_err("cancelled").to_string(), "cancelled");
        assert_eq!(repo.take(), [(expected_path(), 0)]);
        assert_eq!(cdn.take(), [(format!("{ASSET}?{PRIVATE}"), 0)]);
        assert!(fs::read_dir(tmp.path())?.next().is_none());
        Ok(())
    }

    #[test]
    fn suspicious_cache_is_not_a_miss() -> Result<()> {
        let release = current().expect("qualified host");
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let file = root.join(release.asset);
        fs::write(&file, vec![0; release.size])?;
        assert_ne!(hash(&fs::read(&file)?), release.sha256);
        assert!(release.cached(root).is_err());
        fs::remove_file(&file)?;
        std::os::unix::fs::symlink(root.join("absent"), &file)?;
        assert!(release.cached(root).is_err());
        Ok(())
    }

    #[cfg(feature = "plugin-acceptance")]
    #[tokio::test]
    async fn real_computer_asset_through_release_redirect_and_offline_reuse() -> Result<()> {
        use std::os::unix::fs::MetadataExt;
        let release = current().expect("qualified host");
        let bytes = fs::read(std::env::var("TALOS_TEST_COMPUTER_TBND")?)?;
        assert_eq!(bytes.len(), release.size);
        assert_eq!(hash(&bytes), release.sha256);
        let repo = Server::at("github.com", |_| {
            redirect(&format!("https://{CDN}{ASSET}?{PRIVATE}"))
        })
        .await?;
        let cdn = Server::at(CDN, move |_| server::ok(&bytes)).await?;
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let cancel = CancellationToken::new();
        cancel.cancel();
        assert!(
            release
                .download(root, pair(&repo, &cdn), cancel)
                .await
                .is_err()
        );
        assert!(repo.take().is_empty());
        let file = release
            .download(root, pair(&repo, &cdn), CancellationToken::new())
            .await?;
        assert_eq!(file, root.join(release.asset));
        assert_eq!(file.metadata()?.mode() & 0o077, 0);
        assert_eq!(file.metadata()?.nlink(), 1);
        assert_eq!(release.cached(root)?, Some(file.clone()));
        assert_eq!(repo.take(), [(expected_path(), 0)]);
        assert_eq!(cdn.take(), [(format!("{ASSET}?{PRIVATE}"), release.size)]);
        let alias = root.join("linked.tbnd");
        fs::hard_link(&file, &alias)?;
        assert!(release.cached(root).is_err());
        fs::remove_file(alias)?;
        fs::write(&file, vec![1; release.size])?;
        assert!(release.cached(root).is_err());
        assert!(
            release
                .download(root, pair(&repo, &cdn), CancellationToken::new())
                .await
                .is_err()
        );
        assert_eq!(fs::read(&file)?, vec![1; release.size]);
        assert!(repo.take().is_empty() && cdn.take().is_empty());
        Ok(())
    }
}
