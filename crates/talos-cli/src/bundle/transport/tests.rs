//! Exercise the real HTTPS client and operator request on a private test server.
use super::*;
use crate::bundle::{BundleCommand, Download};
use anyhow::Result;
use clap::Parser;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use talos_plugin::{ResolutionLimits, signed};
use tokio_util::sync::CancellationToken;

mod github;
mod mirror;
mod repository;
pub(in crate::bundle) use repository::{language_file, language_file_with_tables};
mod server;
use server::{Server, response};

type Files = BTreeMap<String, Vec<u8>>;
const BASE: &str = "https://plugins.example.org";
const V1: &str = "0.3.0";
const V2: &str = "0.3.1";

fn hash(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}

fn private_root(tmp: &tempfile::TempDir) -> Result<PathBuf> {
    #[cfg(windows)]
    let base = tmp.path().to_owned();
    #[cfg(not(windows))]
    let base = tmp.path().canonicalize()?;
    Ok(base.join("store"))
}

fn args(lang: &str, pin: &str, root: &Path, v: &str) -> Result<Download> {
    let cli = crate::Cli::try_parse_from([
        "talos",
        "bundle",
        "download",
        lang,
        "--version",
        v,
        "--source",
        &format!("{BASE}/{lang}"),
        "--root-sha256",
        pin,
        "--root",
        root.to_str().expect("test path"),
    ])?;
    let Some(crate::TalosCommand::Bundle {
        command: BundleCommand::Download(args),
    }) = cli.command
    else {
        anyhow::bail!("CLI route")
    };
    Ok(args)
}

async fn invoke(request: &Download, server: &Server) -> Result<Option<Value>> {
    let client = server.client();
    let req = request.clone();
    tokio::task::spawn_blocking(move || {
        req.retrieve(
            ResolutionLimits::default(),
            CancellationToken::new(),
            client,
        )
    })
    .await?
}

fn snapshot(root: &Path) -> Result<BTreeMap<PathBuf, String>> {
    let mut files = BTreeMap::new();
    if root.exists() {
        for entry in fs::read_dir(root)? {
            let path = entry?.path();
            if path.is_dir() {
                files.extend(snapshot(&path)?);
            } else {
                files.insert(path.clone(), hash(&fs::read(path)?));
            }
        }
    }
    Ok(files)
}

fn assert_discovery(root: &Path, id: &str, version: &str) -> Result<()> {
    use talos_plugin::signed::discovery::{self, Evidence};
    let before = snapshot(root)?;
    let list = discovery::inspect(root, None, || false);
    assert!(list.managed_only && list.issues.is_empty(), "{list:?}");
    let selected = list
        .rows
        .iter()
        .find(|row| row.bundle_id.as_deref() == Some(id))
        .expect("known ID");
    assert_eq!(selected.version.as_deref(), Some(version));
    assert_eq!(selected.component_id.as_deref(), Some(id));
    assert_eq!(selected.carrier, Some("wasm"));
    assert_eq!(selected.evidence, Evidence::Verified);
    assert_eq!(selected.eligible, Some(true));
    assert_eq!(selected.loaded, None);
    let session = discovery::inspect(root, Some(&[]), || false);
    assert!(session.rows.iter().all(|row| row.loaded == Some(false)));
    assert_eq!(session.rows.len(), 2);
    for row in session.rows {
        let found = root.join(row.bundle_id.as_ref().expect("managed")).exists();
        assert_eq!(
            row.evidence,
            if found {
                Evidence::Verified
            } else {
                Evidence::Missing
            }
        );
    }
    assert_eq!(before, snapshot(root)?);
    Ok(())
}

async fn qualify(repos: [(Files, String, [&str; 2]); 2]) -> Result<()> {
    let mut all = Files::new();
    let languages = ["rust", "python"];
    for (lang, (files, _, _)) in languages.iter().zip(&repos) {
        for (path, bytes) in files {
            all.insert(format!("/{lang}/{path}"), bytes.clone());
        }
    }
    mirror::qualify(&repos, &all).await?;
    github::qualify(&repos).await?;
    let server = Server::new(move |path| response(&all, path)).await?;
    for order in [[0, 1], [1, 0]] {
        let temp = tempfile::tempdir()?;
        let root = private_root(&temp)?;
        for i in order.into_iter().chain(order) {
            let lang = languages[i];
            let id = format!("talos-language-{lang}");
            let other = root.join(format!("talos-language-{}", languages[1 - i]));
            let original = snapshot(&other)?;
            let (files, pin, versions) = &repos[i];
            let [first, next] = *versions;
            let version = if root.join(&id).exists() { next } else { first };
            let mut req = args(lang, pin, &root, version)?;
            let before = snapshot(&root)?;
            let offer = invoke(&req, &server).await?.expect("preview");
            let preview = &offer["preview"];
            assert_eq!(preview["download"]["language"], lang);
            assert_eq!(preview["download"]["domain"], "talos.language-download.v1");
            assert_eq!(preview["source"], format!("{BASE}/{lang}/"));
            assert_eq!(preview["bundle_id"], id);
            assert_eq!(preview["blocked"], Value::Null);
            assert_eq!(offer["archive_verified"], false);
            let name = preview["download"]["file"].as_str().expect("file");
            let bytes = &files[name];
            let digest = hash(bytes);
            assert_eq!(
                name,
                format!("targets/{digest}.{id}-{version}-portable.tbnd")
            );
            let metadata = [
                "1.root.json",
                "2.root.json",
                "timestamp.json",
                "1.snapshot.json",
                "1.targets.json",
            ]
            .map(|name| {
                let key = format!("metadata/{name}");
                (
                    format!("/{lang}/{key}"),
                    files.get(&key).map_or(0, Vec::len),
                )
            });
            assert_eq!(server.take(), metadata);
            assert_eq!(snapshot(&root)?, before);
            req.approve = Some(hash(&repository::canonical(preview.clone())));
            assert_eq!(req.approve.as_deref(), offer["approval_sha256"].as_str());
            assert!(invoke(&req, &server).await?.is_none());
            let mut expected = [metadata.as_slice(), metadata.as_slice()].concat();
            expected.push((format!("/{lang}/{name}"), bytes.len()));
            assert_eq!(server.take(), expected);
            assert_eq!(
                fs::read(
                    root.join(&id)
                        .join("versions")
                        .join(version)
                        .join("bundle.tbnd")
                )?,
                *bytes
            );
            assert_discovery(&root, &id, version)?;
            assert!(server.take().is_empty());
            let selection = root.join(&id).join("selection.json");
            let selected: Value = serde_json::from_slice(&fs::read(&selection)?)?;
            assert_eq!(
                selected["current"]["https_source"],
                format!("{BASE}/{lang}/")
            );
            assert_eq!(selected["current"]["release"]["hashes"]["sha256"], digest);
            eprintln!(
                "HTTPS {lang} {version} metadata per inspection {} target {} SHA-256 {digest}",
                metadata.iter().map(|m| m.1).sum::<usize>(),
                bytes.len()
            );
            req.approve = None;
            let warm = invoke(&req, &server).await?.expect("repeat offer");
            req.approve = Some(warm["approval_sha256"].as_str().expect("approved").into());
            assert!(invoke(&req, &server).await?.is_none());
            assert_eq!(
                server.take(),
                [
                    metadata.as_slice(),
                    metadata.as_slice(),
                    metadata.as_slice()
                ]
                .concat()
            );
            if version == next {
                // No access to the HTTPS server or a local payload on rollback.
                let source = temp.path().join(&id).join("repository");
                fs::create_dir_all(source.join("metadata"))?;
                for (key, bytes) in files.iter().filter(|(key, _)| key.starts_with("metadata/")) {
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
                let digest = signed::preview(&rollback, limits, || false)?.approval_digest()?;
                signed::apply(&rollback, &digest, limits, || false)?;
                let old: Value = serde_json::from_slice(&fs::read(&selection)?)?;
                assert_eq!(old["current"]["release"]["custom"]["version"], first);
                assert_discovery(&root, &id, first)?;
                assert!(server.take().is_empty());

                // The retained receipt is not an HTTPS cache hit. An uninstall
                // invalidates the prior offer and leaves no rollback slot.
                let removal = signed::uninstall::preview(&root, &id, limits, || false)?;
                let approval = removal.approval_digest()?;
                signed::uninstall::apply(&root, &id, &approval, limits, || false)?;
                assert!(server.take().is_empty());
                let policy = root.join("discovery.json");
                let excluded = fs::read(&policy)?;
                assert!(invoke(&req, &server).await.is_err());
                assert_eq!(server.take(), metadata);
                req.approve = None;
                let reinstall = invoke(&req, &server).await?.expect("reinstall");
                assert_eq!(server.take(), metadata);
                assert_eq!(reinstall["preview"]["prior_selection"]["schema_version"], 4);
                req.approve = Some(hash(&repository::canonical(reinstall["preview"].clone())));
                assert!(invoke(&req, &server).await?.is_none());
                assert_eq!(server.take(), expected);
                let restored: Value = serde_json::from_slice(&fs::read(&selection)?)?;
                assert_eq!(restored["current"]["release"]["custom"]["version"], next);
                assert_eq!(restored["previous"], Value::Null);
                assert_eq!(fs::read(&policy)?, excluded);
                let clear = signed::policy::Request {
                    root: &root,
                    id: &id,
                    exclusion: None,
                };
                let consent =
                    signed::policy::preview(&clear, limits, || false)?.approval_digest()?;
                signed::policy::apply(&clear, &consent, limits, || false)?;
                assert_discovery(&root, &id, next)?;
                assert!(server.take().is_empty());
            }
            assert_eq!(snapshot(&other)?, original);
        }
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn both_orders_cold_warm_upgrade_and_offline_rollback() -> Result<()> {
    // A new Python release must not require Rust to advance with it.
    let repos = [("rust", [V1, V2]), ("python", ["0.4.9", "0.4.10"])].map(|(lang, versions)| {
        let files = repository::create(lang, versions);
        let pin = hash(&files["metadata/1.root.json"]);
        (files, pin, versions)
    });
    qualify(repos).await?;
    // Optional, separately pinned CI inputs exercise the same assertions.
    if let Some(folder) = std::env::var_os("TALOS_TEST_LANGUAGE_REPOSITORIES") {
        let load = |lang: &str| -> Result<(Files, String, [&str; 2])> {
            let pin = std::env::var(format!(
                "TALOS_TEST_{}_ROOT_SHA256",
                lang.to_ascii_uppercase()
            ))?;
            let root = Path::new(&folder).join(format!("talos-language-{lang}"));
            let mut files = Files::new();
            for dir in ["metadata", "targets"] {
                for item in fs::read_dir(root.join(dir))? {
                    let item = item?;
                    anyhow::ensure!(
                        item.file_type()?.is_file()
                            && item.metadata()?.len() <= 128 * 1024 * 1024
                            && files.len() < 6
                    );
                    let key = format!("{dir}/{}", item.file_name().to_string_lossy());
                    files.insert(key, fs::read(item.path())?);
                }
            }
            anyhow::ensure!(files.len() == 6 && hash(&files["metadata/1.root.json"]) == pin);
            Ok((files, pin, [V1, V2]))
        };
        qualify([load("rust")?, load("python")?]).await?;
    }
    Ok(())
}

#[test]
fn checked_addresses_are_public_and_never_mixed() -> Result<()> {
    let good = "8.8.8.8:443".parse()?;
    validate_addresses(&[good, "[2606:4700:4700::1111]:443".parse()?])?;
    for addr in [
        "127.0.0.1",
        "0.0.0.0",
        "10.1.1.2",
        "100.100.1.2",
        "169.254.1.2",
        "172.30.0.1",
        "192.168.1.1",
        "192.0.2.20",
        "198.18.0.1",
        "224.0.0.1",
        "::",
        "::1",
        "::ffff:127.0.0.1",
        "64:ff9b::1",
        "fc00::1",
        "fe80::1",
        "2001:db8::1",
        "2002::1",
        "3fff::1",
    ] {
        assert!(matches!(
            validate_addresses(&[good, SocketAddr::new(addr.parse()?, 443)]),
            Err(Error::Resolution)
        ));
    }
    assert!(validate_addresses(&[]).is_err());
    assert!(validate_addresses(&[good; MAX_ADDRESSES + 1]).is_err());
    assert!(validate_addresses(&["8.8.8.8:8080".parse()?]).is_err());
    Ok(())
}

#[tokio::test]
async fn tls_status_encoding_and_actual_stream_limits() -> Result<()> {
    let raw = |status: &str, headers: &str, body: &str| {
        format!("HTTP/1.1 {status}\r\nConnection: close\r\n{headers}\r\n\r\n{body}").into_bytes()
    };
    for wire in [
        raw(
            "302 Found",
            "Location: https://plugins.example.org/redirect",
            "",
        ),
        raw("206 Partial Content", "Content-Length: 1", "x"),
        raw("200 OK", "Content-Range: bytes 0-0/2", "x"),
        raw("200 OK", "Content-Encoding: gzip", "x"),
        raw("503 Unavailable", "Content-Length: 6", "secret"),
        raw("200 OK", "Content-Length: 7", "xx"),
        raw(
            "200 OK",
            "Transfer-Encoding: chunked",
            "4\r\nxxxx\r\n6\r\nyyyyyy\r\n0\r\n\r\n",
        ),
        raw("200 OK", "Content-Length: 9", "123456789"),
    ] {
        let server = Server::new(move |_| wire.clone()).await?;
        let error = server
            .client()
            .fetch(&format!("{BASE}/"), "metadata/2.root.json", 8)
            .await
            .expect_err("response fails closed");
        assert!(!error.to_string().contains("secret"));
        assert_eq!(server.take().len(), 1);
    }
    let server = Server::new(|_| server::ok(b"xx")).await?;
    assert!(matches!(
        server
            .client()
            .fetch("https://wrong.example.org/", "metadata/1.root.json", 8)
            .await,
        Err(Error::Transport)
    ));
    let unrelated = Server::new(|_| Vec::new()).await?;
    let mut client = server.client();
    client.fixture = Some((server.address, unrelated.ca.clone()));
    assert!(matches!(
        client
            .fetch(&format!("{BASE}/"), "metadata/1.root.json", 8)
            .await,
        Err(Error::Transport)
    ));
    assert!(server.take().is_empty());
    let mut client = server.client();
    client.metadata = MAX_METADATA - 1;
    assert!(matches!(
        client
            .fetch(&format!("{BASE}/"), "metadata/timestamp.json", 8)
            .await,
        Err(Error::Limit)
    ));
    client.requests = MAX_REQUESTS;
    assert!(matches!(
        client
            .fetch(&format!("{BASE}/"), "targets/file.tbnd", 8)
            .await,
        Err(Error::Limit)
    ));
    assert_eq!(server.take().len(), 1);
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancel_during_payload_preserves_trust_and_releases_lock() -> Result<()> {
    let files = repository::create("rust", [V1, V2]);
    let temp = tempfile::tempdir()?;
    let root = private_root(&temp)?;
    let mut req = args("rust", &hash(&files["metadata/1.root.json"]), &root, V1)?;
    let copy = files.clone();
    let delayed = Server::new(move |p| {
        if p.starts_with("/rust/targets/") {
            Vec::new()
        } else {
            response(&copy, &p[6..])
        }
    })
    .await?;
    let server = Server::new(move |p| response(&files, &p[6..])).await?;
    let offer = invoke(&req, &server).await?.expect("offer");
    req.approve = Some(offer["approval_sha256"].as_str().expect("digest").into());
    let token = CancellationToken::new();
    let stop = token.clone();
    let pending = req.clone();
    let client = delayed.client();
    let job = tokio::task::spawn_blocking(move || {
        pending.retrieve(ResolutionLimits::default(), token, client)
    });
    delayed.wait_for("GET /rust/targets/").await?;
    let base = root.join("talos-language-rust");
    assert!(base.join("trust.json").exists());
    assert!(!base.join("selection.json").exists());
    let mut next = req.clone();
    next.approve = None;
    let updated = invoke(&next, &server).await?.expect("updated offer");
    next.approve = Some(updated["approval_sha256"].as_str().expect("digest").into());
    let competing = invoke(&next, &server).await.expect_err("must contend");
    assert!(matches!(
        competing.downcast_ref::<Error>(),
        Some(Error::Busy)
    ));
    stop.cancel();
    let cancelled = job.await?.expect_err("cancelled");
    assert!(matches!(
        cancelled.downcast_ref::<Error>(),
        Some(Error::Cancelled)
    ));
    assert!(!base.join("selection.json").exists() && !base.join("stage").exists());
    assert!(invoke(&req, &server).await.is_err());
    assert!(server.take().iter().all(|(p, _)| !p.contains("/targets/")));
    assert!(invoke(&next, &server).await?.is_none());
    assert!(base.join("selection.json").is_file());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn timeout_during_metadata_never_writes_or_starts_a_payload() -> Result<()> {
    let server = Server::new(|_| Vec::new()).await?;
    let tmp = tempfile::tempdir()?;
    let root = private_root(&tmp)?;
    let req = args("rust", &"0".repeat(64), &root, V1)?;
    let client = server.client();
    let result = tokio::task::spawn_blocking(move || {
        req.retrieve(
            ResolutionLimits {
                timeout: Duration::from_millis(500),
            },
            CancellationToken::new(),
            client,
        )
    })
    .await?;
    assert!(matches!(
        result.expect_err("deadline").downcast_ref::<Error>(),
        Some(Error::Cancelled)
    ));
    assert!(!root.exists());
    assert!(
        server
            .take()
            .iter()
            .all(|(path, _)| path == "/rust/metadata/1.root.json")
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn downloaded_selections_are_offline_and_gated_by_the_runtime_publication() -> Result<()> {
    use crate::registry::{prepare_plugins, take_explicit_languages};
    use talos_text::{HighlightProvider, LanguageId};

    let temp = tempfile::tempdir()?;
    let root = private_root(&temp)?;
    let mut approvals = installed_choices(&root).await?;
    let before = snapshot(&root)?;
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../talos-plugin/tests/fixtures")
        .canonicalize()?;
    let demo = fixture.join("read-only-demo");
    let rust = LanguageId::parse("rust").expect("rust");
    let python = LanguageId::parse("python").expect("python");
    let registry = crate::mode_print::configured_registry::build_print_tool_registry_with_search(
        vec![],
        temp.path().to_owned(),
        talos_tools::SearchToolConfiguration::Auto,
    )?;
    // Built-ins count alongside explicit packages, before the first managed ABI probe.
    let count = crate::registry::discovery_sources(&registry, &[], &[]).len();
    assert!((1..64).contains(&count));
    let mut packages = Vec::new();
    for i in count..=64 {
        let dir = temp.path().join(format!("demo-{i}"));
        fs::create_dir(&dir)?;
        fs::copy(demo.join("demo.wat"), dir.join("demo.wat"))?;
        let manifest = fs::read_to_string(demo.join("talos-plugin.toml"))?;
        fs::write(
            dir.join("talos-plugin.toml"),
            manifest.replace("read-only-demo", &format!("demo-{i}")),
        )?;
        packages.push(dir.canonicalize()?);
    }
    assert!(
        prepare_plugins(&registry, &packages, &approvals)
            .await
            .is_err()
    );
    packages.pop();
    let mut batch = prepare_plugins(&registry, &packages, &approvals).await?;
    let active = take_explicit_languages(&mut batch)
        .map_err(anyhow::Error::msg)?
        .expect("prepared");
    assert_eq!(active.store.as_deref(), Some(root.as_path()));
    assert_eq!(active.managed.len(), 2);
    assert!(!active.context.supports(&rust));
    active.publish();
    assert!(active.context.supports(&rust));
    assert!(active.context.supports(&python));
    assert!(
        prepare_plugins(&registry, &[fixture.join("language-provider")], &approvals)
            .await
            .is_err()
    );
    approvals.choices.reverse();
    approvals.choices[1].1 = "0".repeat(64);
    assert!(prepare_plugins(&registry, &[], &approvals).await.is_err());
    assert!(active.context.supports(&rust));
    let retained = active.context.clone();
    active.retire();
    assert!(active.managed.iter().all(|binding| !binding.is_active()));
    assert!(!retained.supports(&python));
    assert!(retained.with_symbols(|_| ()).is_none());
    assert_eq!(before, snapshot(&root)?);
    Ok(())
}

async fn installed_choices(root: &Path) -> Result<crate::bundle::SessionChoices> {
    use crate::bundle::SessionChoices;
    use signed::download::Language;
    let mut approvals = SessionChoices {
        bundle_root: Some(root.to_owned()),
        ..Default::default()
    };
    for language in [Language::Rust, Language::Python] {
        let lang = language.name();
        let files = repository::create(lang, [V1, V2]);
        let pin = hash(&files["metadata/1.root.json"]);
        let server = Server::new(move |path| {
            response(&files, path.trim_start_matches(&format!("/{lang}/")))
        })
        .await?;
        let mut request = args(lang, &pin, root, V1)?;
        let offer = invoke(&request, &server).await?.expect("preview");
        request.approve = Some(offer["approval_sha256"].as_str().expect("approval").into());
        invoke(&request, &server).await?;
        drop(server);
        let preview = signed::session::preview(root, language, Default::default(), || false)?;
        approvals
            .choices
            .push((language, preview.approval_digest()?));
    }
    Ok(approvals)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tui_replacement_prepared_before_revocation_checks_again_on_dispatch() -> Result<()> {
    use crate::session_transition::{SessionTransition, session_plugins};
    use crate::tui_runtime_builder::TuiRuntimeBuilder;
    use signed::{discovery::Exclusion, policy};
    use std::sync::Arc;
    use talos_session::SessionManager;
    use tokio::sync::{mpsc, watch};

    let temp = tempfile::tempdir()?;
    let root = private_root(&temp)?;
    let choices = installed_choices(&root).await?;
    let workspace = temp.path().to_owned();
    let manager = SessionManager::with_dir(workspace.join("sessions"));
    let session = manager.create_session("revocation", "workspace")?;
    let (ui, _outputs) = mpsc::unbounded_channel();
    let handler = Arc::new(crate::registry::TuiApprovalHandler::new(
        ui,
        workspace.clone(),
    ));
    let builder = TuiRuntimeBuilder::new(
        Arc::new(talos_plugin::HookRegistry::new()),
        workspace,
        manager,
        handler,
        vec![],
        false,
        true,
    )
    .with_session_languages(choices);
    let config = talos_config::Config::default();
    let original = builder.build(&config, &session, vec![]).await?;
    let mut owner = SessionTransition::new(original.handle.sq_tx, session.clone()).expect("owner");
    let (route_tx, route_rx) = watch::channel(owner.bind_active_sender());
    let (session_tx, _session_rx) = watch::channel(session.clone());
    let (bridge_tx, _bridge_rx) = mpsc::unbounded_channel();
    let mut actor = original.actor;
    let join = tokio::spawn(async move { actor.run().await });
    let stop = CancellationToken::new();
    let scheduler = original.pending_scheduler.spawn(
        route_rx.borrow().clone(),
        owner.active_generation(),
        stop.clone(),
    );
    owner
        .attach_active_runtime(join, stop, scheduler)
        .expect("runtime");
    let current = || {
        session_plugins(&route_rx.borrow())
            .expect("plugins")
            .languages
            .expect("languages")
    };
    let symbols = |runtime: &crate::language_routing::SessionLanguages, lang: &str| {
        runtime
            .context
            .with_symbols(|p| p.list_symbols(lang, "", "sample", None))
    };
    let old = current();
    assert_eq!(
        symbols(&old, "rust").expect("active").expect("guest")[0].name,
        "rust"
    );
    let replacement = builder.prepare(&config, &session).await?;
    for exclusion in [Some(Exclusion::Disabled), None] {
        let req = policy::Request {
            root: &root,
            id: "talos-language-rust",
            exclusion,
        };
        let token = policy::preview(&req, Default::default(), || false)?.approval_digest()?;
        policy::apply(&req, &token, Default::default(), || false)?;
    }
    let unchanged = snapshot(&root)?;
    assert!(builder.prepare(&config, &session).await.is_err());
    assert!(symbols(&old, "rust").expect("active").is_err());
    assert_eq!(
        symbols(&old, "python").expect("active").expect("guest")[0].name,
        "python"
    );

    owner.quiesce_same_session(&session).await.expect("retire");
    let next = replacement.finish(vec![]);
    owner
        .prepare(next.handle, session.clone())
        .expect("replacement");
    let committed = owner
        .commit(next.actor, next.pending_scheduler)
        .await
        .expect("commit");
    owner
        .publish_commit(committed, session, &session_tx, &route_tx, &bridge_tx)
        .await
        .expect("publication");
    let published = current();
    assert!(!Arc::ptr_eq(&old, &published));
    assert!(symbols(&old, "python").is_none());
    assert!(symbols(&published, "rust").expect("active").is_err());
    assert_eq!(
        symbols(&published, "python")
            .expect("active")
            .expect("guest")[0]
            .name,
        "python"
    );
    for binding in &published.managed {
        assert_eq!(binding.is_active(), binding.language().name() == "python");
    }
    owner.shutdown().await.expect("provider shutdown");
    assert!(symbols(&published, "python").is_none());
    assert_eq!(snapshot(&root)?, unchanged);
    Ok(())
}

#[test]
fn mirror_cli_selects_one_ordered_alternate() {
    let parsed = crate::Cli::try_parse_from([
        "talos",
        "bundle",
        "download",
        "rust",
        "--mirror",
        "https://regional.example.org/rust/",
        "--source",
        "https://plugins.example.org/rust/",
        "--version",
        V1,
        "--root-sha256",
        &"ab".repeat(32),
    ]);
    let Some(crate::TalosCommand::Bundle {
        command: BundleCommand::Download(req),
    }) = parsed.expect("allow ordered pair").command
    else {
        panic!("download")
    };
    assert_eq!(req.source, "https://plugins.example.org/rust/");
    assert_eq!(
        req.mirror.as_deref(),
        Some("https://regional.example.org/rust/")
    );
}

#[test]
fn future_language_choices_are_local_commands_without_root_overrides() -> Result<()> {
    use crate::Cli;
    for op in ["prepare-choice", "remember", "forget", "add", "remove"] {
        for name in ["rust", "python"] {
            let base = ["talos", "bundle", op, name];
            assert!(Cli::try_parse_from(base).is_ok());
            assert!(Cli::try_parse_from(base.into_iter().chain(["--root", "/workspace"])).is_err());
        }
        for name in ["rs", "py", "Rust", "talos-language-python"] {
            assert!(Cli::try_parse_from(["talos", "bundle", op, name]).is_err());
        }
    }
    assert!(Cli::try_parse_from(["talos", "--bundle-root", "/workspace", "--tui"]).is_err());
    assert!(
        Cli::try_parse_from(["talos", "--no-saved-languages", "--tui"])?
            .session_languages
            .no_saved_languages
    );
    Ok(())
}
