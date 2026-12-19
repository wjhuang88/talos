//! Compatibility vectors across offline and explicitly approved HTTPS installs.
use super::*;
use download::{Language, Request as Online};

const BASE: &str = "https://plugins.example.org/rust/";
const RUST_ID: &str = "talos-language-rust";

#[path = "history_tests.rs"]
mod history_tests;

#[path = "demand_tests.rs"]
mod demand_tests;

#[path = "publisher_tests.rs"]
mod publisher_tests;

#[path = "refresh_tests.rs"]
mod refresh_tests;

#[path = "mirror_tests.rs"]
mod mirror_tests;

#[cfg(all(feature = "wasm", feature = "code-intelligence"))]
#[path = "session_tests.rs"]
mod session_tests;

fn portable(version: &str, change: impl FnOnce(String) -> String) -> Test<Vec<u8>> {
    language_archive(version, module()?, change)
}

fn language_archive(
    version: &str,
    wasm: Vec<u8>,
    change: impl FnOnce(String) -> String,
) -> Test<Vec<u8>> {
    let mut manifest = format!(
        r#"schema_version = 3
[bundle]
id = "{RUST_ID}"
version = "{version}"
host_protocol_min = 1
host_protocol_max = 1
[[components]]
id = "{RUST_ID}"
capability = "language.rust"
capability_version = "1.0.0"
carrier = "wasm"
abi = 2
target = "portable"
entry = "plugins/{RUST_ID}/provider.wasm"
size = {}
digest = "sha256:{}"
"#,
        wasm.len(),
        digest(&wasm)
    );
    let mut data = Vec::new();
    for name in ["license", "third-party-notices.txt"] {
        data.extend_from_slice(name.as_bytes());
        manifest.push_str(&format!(
            "[[assets]]\nentry = \"assets/{name}\"\nsize = {}\ndigest = \"sha256:{}\"\n",
            name.len(),
            digest(name.as_bytes())
        ));
    }
    data.extend_from_slice(&wasm);
    Ok(tbnd(&change(manifest), &data))
}

impl Repo {
    fn language() -> Test<Self> {
        let mut r = Self::new()?;
        r.targets = json!({});
        for v in [V1, V2] {
            r.add_for(RUST_ID, v, "portable", &portable(v, |m| m)?)?;
        }
        r.chain(1, 1, 1)?;
        Ok(r)
    }

    fn online(&self, version: &'static str) -> Online<'_> {
        Online {
            root: &self.root,
            base: BASE,
            pin: &self.pin,
            language: Language::Rust,
            version,
        }
    }

    fn fetch(&self, file: &str, limit: usize) -> Result<Option<Vec<u8>>> {
        let path = self.source.join(file);
        if !path.exists() {
            return Ok(None);
        }
        let bytes = fs::read(path)?;
        assert!(bytes.len() <= limit);
        Ok(Some(bytes))
    }

    fn offer(&self, version: &'static str) -> Result<Preview<'_>> {
        download::preview(
            &self.online(version),
            ResolutionLimits::default(),
            || false,
            |p, n| self.fetch(p, n),
        )
    }

    fn install_online(&self, version: &'static str) -> Result<()> {
        let approval = self.offer(version)?.approval_digest()?;
        download::apply(
            &self.online(version),
            &approval,
            ResolutionLimits::default(),
            || false,
            |p, n| self.fetch(p, n),
        )
    }
}

#[test]
fn offline_approval_keeps_the_schema_two_digest() -> Test {
    // Serialization vector only. Replace random key material and temp paths
    // after previewing a valid repository. The digest is independently
    // calculated from the sorted, compact schema 2 JSON on the host baseline.
    let r = Repo::language()?;
    let req = Request {
        id: RUST_ID,
        ..r.request(Action::Install(V1))
    };
    let mut offer = preview(&req, ResolutionLimits::default(), || false)?;
    let root: Envelope = serde_json::from_value(json!({
        "signed": {"_type":"root", "version":1, "spec_version":"1.0.36",
            "expires":FUTURE, "consistent_snapshot":true, "keys":{}, "roles":{}},
        "signatures":[]
    }))?;
    let pin = digest(&canonical(&root)?);
    offer.source = Origin::Local(Path::new("/mirror"));
    offer.destination = Path::new("/store");
    offer.initial_root_sha256 = &pin;
    offer.verified_chain = vec![Proof::of(&root)?];
    offer.final_root = Proof::of(&root)?;
    offer.proposed_selection = Some(serde_json::from_value(json!({
        "schema_version":2, "previous":null,
        "current":{"schema_version":2, "source":"/mirror", "pin":pin,
            "root_sha256":pin, "root_version":1, "signers":["b".repeat(64)],
            "release":{"length":64, "hashes":{"sha256":"c".repeat(64)},
                "custom":{"schema_version":2,"bundle_id":RUST_ID,"version":V1,"target":"portable"}}}
    }))?);
    assert_eq!(
        offer.approval_digest()?,
        "80af2942b537733a28f0e60f588d501b1734d2d412444d1912bcef224693e5f9"
    );
    Ok(())
}

#[test]
fn local_record_round_trip_mixed_upgrade_and_offline_downgrade() -> Test {
    #[derive(serde::Deserialize, serde::Serialize)]
    #[serde(deny_unknown_fields)]
    struct LegacyReceipt {
        schema_version: u8,
        source: PathBuf,
        pin: String,
        root_sha256: String,
        root_version: u64,
        signers: Vec<String>,
        release: target::Target,
    }

    let r = Repo::language()?;
    let limits = ResolutionLimits::default();
    let local = Request {
        id: RUST_ID,
        ..r.request(Action::Install(V1))
    };
    let approval = preview(&local, limits, || false)?.approval_digest()?;
    assert!(matches!(
        download::apply(
            &r.online(V1),
            &approval,
            limits,
            || false,
            |p, n| r.fetch(p, n)
        ),
        Err(Error::Consent)
    ));
    assert!(!r.root.exists());
    apply(&local, &approval, limits, || false)?;
    let base = r.root.join(RUST_ID);
    let receipt = |version: &str| base.join("versions").join(version).join("receipt.json");
    let original = fs::read(receipt(V1))?;
    let legacy: LegacyReceipt = serde_json::from_slice(&original)?;
    assert_eq!(legacy.schema_version, 2);
    assert_eq!(legacy.source, r.source);
    assert_eq!(local::encode(&legacy)?, original);
    let approval = r.offer(V2)?.approval_digest()?;
    let upgrade = Request {
        action: Action::Install(V2),
        ..local
    };
    assert!(matches!(
        apply(&upgrade, &approval, limits, || false),
        Err(Error::Consent)
    ));
    r.install_online(V2)?;
    let mixed_path = base.join("selection.json");
    let mixed: Value = serde_json::from_slice(&fs::read(&mixed_path)?)?;
    assert_eq!(mixed["schema_version"], 3);
    assert_eq!(mixed["current"]["https_source"], BASE);
    assert!(mixed["current"].get("source").is_none());
    assert_eq!(mixed["previous"], serde_json::to_value(legacy)?);
    let new = fs::read(receipt(V2))?;
    assert!(serde_json::from_slice::<LegacyReceipt>(&new).is_err());
    let trust = fs::read(base.join("trust.json"))?;
    let rollback = Request {
        action: Action::Rollback,
        ..local
    };
    apply(
        &rollback,
        &preview(&rollback, limits, || false)?.approval_digest()?,
        limits,
        || false,
    )?;
    let old: Value = serde_json::from_slice(&fs::read(&mixed_path)?)?;
    assert_eq!(old["schema_version"], 2);
    assert_eq!(old["current"], mixed["previous"]);
    assert_eq!(fs::read(receipt(V1))?, original);
    assert_eq!(fs::read(receipt(V2))?, new);
    assert_eq!(fs::read(base.join("trust.json"))?, trust);
    assert_eq!(
        status(&r.root, RUST_ID, limits, || false)?.eligibility,
        "eligible"
    );
    Ok(())
}

#[test]
fn invalid_endpoints_and_wrong_pins_never_reach_a_target() -> Test {
    let r = Repo::language()?;
    let limits = ResolutionLimits::default();
    for base in [
        "http://plugins.example.org/",
        "https://plugins.example.org:444/",
        "https://127.0.0.1/",
        "https://[::1]/",
        "https://u:p@plugins.example.org/",
        "https://host/",
        "https://app.local/",
        "https://a.b/",
        "https://Plugins.example.org/",
        "https://-a.example.org/",
        "https://x.example.org./",
        "https://app.example.org//",
        "https://plugins.example.org/../",
        "https://plugins.example.org/./",
        "https://plugins.example.org/%2F/",
        "https://plugins.example.org/a\\b/",
        "https://plugins.example.org/a?query=secret/",
        "https://plugins.example.org/#fragment/",
        "https://plugins.example.org/%2e%2e/path/",
        "https://plugins.example.org/a//b/",
    ] {
        let req = Online {
            base,
            ..r.online(V1)
        };
        assert!(
            matches!(
                download::preview(&req, limits, || false, |_, _| panic!("invalid base")),
                Err(Error::Endpoint)
            ),
            "{base}"
        );
    }
    let pin = "0".repeat(64);
    let mut seen = Vec::new();
    let req = Online {
        pin: &pin,
        ..r.online(V1)
    };
    assert!(matches!(
        download::preview(
            &req,
            limits,
            || false,
            |p, n| {
                seen.push(p.to_owned());
                r.fetch(p, n)
            }
        ),
        Err(Error::Pin)
    ));
    assert_eq!(seen, ["metadata/1.root.json"]);
    let req = Online {
        language: Language::Python,
        ..r.online(V1)
    };
    assert!(matches!(
        download::preview(&req, limits, || false, |p, n| r.fetch(p, n)),
        Err(Error::Identity)
    ));
    assert!(!r.root.exists());
    Ok(())
}

#[test]
fn changing_mirror_version_or_verified_offer_needs_new_consent() -> Test {
    let r = Repo::language()?;
    let limits = ResolutionLimits::default();
    let approval = r.offer(V1)?.approval_digest()?;
    assert_eq!(approval, r.offer(V1)?.approval_digest()?);
    let other = Online {
        base: "https://mirror.example.org/rust/",
        ..r.online(V1)
    };
    for req in [other, r.online(V2)] {
        assert!(matches!(
            download::apply(
                &req,
                &approval,
                limits,
                || false,
                |p, n| {
                    assert!(p.starts_with("metadata/"));
                    r.fetch(p, n)
                }
            ),
            Err(Error::Consent)
        ));
        assert!(!r.root.exists());
    }
    let mut roots = 0;
    let result = download::apply(
        &r.online(V1),
        &approval,
        limits,
        || false,
        |p, n| {
            assert!(p.starts_with("metadata/"));
            if p == "metadata/1.root.json" {
                roots += 1;
                if roots == 2 {
                    r.chain(2, 2, 2).expect("competing publisher");
                }
            }
            r.fetch(p, n)
        },
    );
    assert!(matches!(result, Err(Error::Consent)));
    assert_eq!(roots, 2);
    assert!(!r.root.try_exists()?, "changed offer created a store");
    Ok(())
}

#[test]
fn changed_offer_preserves_existing_directories_and_writer_lock() -> Test {
    let r = Repo::language()?;
    let base = r.root.join(RUST_ID);
    local::mkdir(&r.root)?;
    let sentinel = r.root.join("keep");
    fs::write(&sentinel, b"preserve")?;
    for round in 1..=3 {
        if round == 2 {
            local::mkdir(&base)?;
        }
        if round == 3 {
            drop(local::lock(&r.root, RUST_ID)?);
        }
        let approval = r.offer(V1)?.approval_digest()?;
        let mut roots = 0;
        let result = download::apply(
            &r.online(V1),
            &approval,
            ResolutionLimits::default(),
            || false,
            |p, n| {
                assert!(p.starts_with("metadata/"));
                if p == "metadata/1.root.json" {
                    roots += 1;
                    if roots == 2 {
                        let next = round + 1;
                        r.chain(next, next, next).expect("changed offer");
                    }
                }
                r.fetch(p, n)
            },
        );
        assert!(matches!(result, Err(Error::Consent)));
        assert_eq!(roots, 2);
        assert_eq!(fs::read(&sentinel)?, b"preserve");
        assert_eq!(
            fs::read_dir(&r.root)?.count(),
            if round == 1 { 1 } else { 2 }
        );
        assert_eq!(base.try_exists()?, round >= 2);
        if round >= 2 {
            assert_eq!(fs::read_dir(&base)?.count(), usize::from(round == 3));
        }
        if round == 3 {
            assert_eq!(fs::metadata(base.join("install.lock"))?.len(), 0);
        }
    }
    Ok(())
}

#[test]
fn competing_first_install_during_recheck_preserves_the_winner() -> Test {
    let r = Repo::language()?;
    let approval = r.offer(V1)?.approval_digest()?;
    let base = r.root.join(RUST_ID);
    let mut winner = None;
    let mut roots = 0;
    let result = download::apply(
        &r.online(V1),
        &approval,
        ResolutionLimits::default(),
        || false,
        |p, n| {
            assert!(p.starts_with("metadata/"));
            if p == "metadata/1.root.json" {
                roots += 1;
                if roots == 2 {
                    r.install_online(V2)?;
                    winner = Some((
                        fs::read(base.join("trust.json"))?,
                        fs::read(base.join("selection.json"))?,
                    ));
                }
            }
            r.fetch(p, n)
        },
    );
    assert_eq!(roots, 2);
    assert!(matches!(result, Err(Error::Busy)), "{result:?}");
    let (trust, selected) = winner.expect("competing installation completed");
    assert_eq!(fs::read(base.join("trust.json"))?, trust);
    assert_eq!(fs::read(base.join("selection.json"))?, selected);
    let selection: Value = serde_json::from_slice(&selected)?;
    assert_eq!(selection["current"]["release"]["custom"]["version"], V2);
    assert!(!base.join("versions").join(V1).try_exists()?);
    Ok(())
}

#[test]
fn versions_without_trust_remain_unmanaged() -> Test {
    let r = Repo::language()?;
    let base = r.root.join(RUST_ID);
    local::mkdir(&r.root)?;
    local::mkdir(&base)?;
    let versions = base.join("versions");
    local::mkdir(&versions)?;
    fs::write(versions.join("keep"), b"unrelated")?;
    assert!(matches!(r.offer(V1), Err(Error::Unmanaged)));
    assert_eq!(fs::read(versions.join("keep"))?, b"unrelated");
    assert_eq!(fs::read_dir(base)?.count(), 1);
    Ok(())
}

#[test]
fn approved_withdrawal_and_failed_transfer_keep_floors() -> Test {
    let mut r = Repo::language()?;
    r.install_online(V1)?;
    let base = r.root.join(RUST_ID);
    let limits = ResolutionLimits::default();
    let old = fs::read(base.join("selection.json"))?;
    r.targets
        .as_object_mut()
        .ok_or("targets")?
        .remove(&format!("{RUST_ID}-{V1}-portable.tbnd"));
    r.chain(2, 2, 2)?;
    let preview = r.offer(V1)?;
    assert!(preview.blocked.is_some());
    let eligibility = || status(&r.root, RUST_ID, limits, || false).map(|s| s.eligibility);
    assert_eq!(eligibility()?, "eligible");
    let result = download::apply(
        &r.online(V1),
        &preview.approval_digest()?,
        limits,
        || false,
        |p, n| {
            assert!(p.starts_with("metadata/"));
            r.fetch(p, n)
        },
    );
    assert!(matches!(result, Err(Error::Ineligible)));
    assert_eq!(eligibility()?, "withdrawn");
    r.chain(3, 3, 3)?;
    for truncate in [true, false] {
        let approval = r.offer(V2)?.approval_digest()?;
        let result = download::apply(
            &r.online(V2),
            &approval,
            limits,
            || false,
            |p, n| {
                let mut data = r.fetch(p, n)?;
                if p.starts_with("targets/") {
                    let bytes = data.as_mut().expect("fixture target");
                    if truncate {
                        bytes.pop();
                    } else {
                        bytes[0] ^= 1;
                    }
                }
                Ok(data)
            },
        );
        assert!(matches!(result, Err(Error::Integrity)));
        assert_eq!(old, fs::read(base.join("selection.json"))?);
        assert!(!base.join("versions").join(V2).exists());
        assert_eq!(eligibility()?, "withdrawn");
    }
    r.chain(2, 2, 2)?;
    assert!(matches!(r.offer(V2), Err(Error::Replay)));
    r.chain(3, 3, 3)?;
    r.install_online(V2)?;
    assert_eq!(eligibility()?, "eligible");
    Ok(())
}

#[test]
fn authentic_root_rotation_requires_contiguous_history_and_fresh_chain() -> Test {
    let mut r = Repo::language()?;
    r.install_online(V1)?;
    let retired = std::mem::replace(&mut r.keys[0], key());
    let next = r.root_role(2);
    r.write("2.root.json", &sign(&next, &[&r.keys[0]]))?;
    assert!(r.offer(V2).is_err());
    r.write("2.root.json", &sign(&next, &[&retired, &r.keys[0]]))?;
    r.install_online(V2)?;
    assert_eq!(
        serde_json::to_value(r.offer(V2)?)?["final_root"]["version"],
        2
    );
    fs::remove_file(r.metadata("2.root.json"))?;
    assert!(matches!(r.offer(V2), Err(Error::Rotation)));
    r.write("2.root.json", &sign(&next, &[&retired, &r.keys[0]]))?;
    let mut expired = r.body("timestamp.json")?;
    expired["version"] = json!(2);
    expired["expires"] = json!(PAST);
    r.write("timestamp.json", &sign(&expired, &[&r.keys[1]]))?;
    assert!(matches!(r.offer(V2), Err(Error::Expired)));
    Ok(())
}

#[test]
fn signed_language_profile_is_mandatory_on_download_and_cache_hit() -> Test {
    for (from, to) in [
        ("language.rust", "language.python"),
        ("abi = 2", "abi = 1"),
        ("carrier = \"wasm\"", "carrier = \"process\""),
        ("target = \"portable\"", "target = \"native\""),
        ("assets/license", "assets/other"),
        ("assets/third-party-notices.txt", "assets/file"),
        (
            "plugins/talos-language-rust/provider.wasm",
            "plugins/wrong/provider.wasm",
        ),
    ] {
        let mut r = Repo::language()?;
        let bytes = portable(V1, |m| m.replace(from, to))?;
        r.add_for(RUST_ID, V1, "portable", &bytes)?;
        r.chain(2, 2, 2)?;
        assert!(
            matches!(r.install_online(V1), Err(Error::Archive | Error::Identity)),
            "{from}"
        );
        assert!(!r.root.join(RUST_ID).join("selection.json").exists());
    }
    let mut r = Repo::language()?;
    let bytes = portable(V1, |m| m.replace("language.rust", "language.python"))?;
    r.add_for(RUST_ID, V1, "portable", &bytes)?;
    r.chain(2, 2, 2)?;
    let local = Request {
        id: RUST_ID,
        ..r.request(Action::Install(V1))
    };
    let limits = ResolutionLimits::default();
    apply(
        &local,
        &preview(&local, limits, || false)?.approval_digest()?,
        limits,
        || false,
    )?;
    let approval = r.offer(V1)?.approval_digest()?;
    let outcome = download::apply(
        &r.online(V1),
        &approval,
        limits,
        || false,
        |p, n| {
            assert!(p.starts_with("metadata/"));
            r.fetch(p, n)
        },
    );
    assert!(matches!(outcome, Err(Error::Identity)));
    Ok(())
}

#[test]
fn cancellation_during_publication_removes_only_private_staging() -> Test {
    let r = Repo::language()?;
    r.install_online(V1)?;
    let base = r.root.join(RUST_ID);
    let previous = fs::read(base.join("selection.json"))?;
    let sentinel = base.join("keep.txt");
    fs::write(&sentinel, b"preserve")?;
    for name in ["stage/bundle.tbnd", "selection.pending"] {
        let approval = r.offer(V2)?.approval_digest()?;
        let result = download::apply(
            &r.online(V2),
            &approval,
            ResolutionLimits::default(),
            || base.join(name).exists(),
            |p, n| r.fetch(p, n),
        );
        assert!(matches!(result, Err(Error::Cancelled)));
        assert!(!base.join("stage").exists() && !base.join("selection.pending").exists());
        assert_eq!(fs::read(&sentinel)?, b"preserve");
        assert_eq!(fs::read(base.join("selection.json"))?, previous);
    }
    let approval = r.offer(V2)?.approval_digest()?;
    download::apply(
        &r.online(V2),
        &approval,
        ResolutionLimits::default(),
        || false,
        |p, n| {
            assert!(
                p.starts_with("metadata/"),
                "recovery must reuse the verified version"
            );
            r.fetch(p, n)
        },
    )?;
    Ok(())
}

#[test]
fn refuse_unknown_or_mixed_receipt_sources_without_contacting_repository() -> Test {
    let r = Repo::language()?;
    r.install_online(V1)?;
    let base = r.root.join(RUST_ID);
    let path = base.join("versions").join(V1).join("receipt.json");
    let original = String::from_utf8(fs::read(&path)?)?;
    let source = format!(r#""https_source":"{BASE}""#);
    for changed in [
        original.replace("\"schema_version\":3", "\"schema_version\":4"),
        original.replace("\"schema_version\":3", "\"schema_version\":2"),
        original.replace(BASE, "https://user:pass@mirror.example.org/"),
        original.replace(&source, &format!(r#""source":"/local",{source}"#)),
        original.replace(&format!("{source},"), ""),
    ] {
        assert_ne!(changed, original);
        fs::write(&path, changed)?;
        assert!(matches!(
            download::preview(
                &r.online(V1),
                ResolutionLimits::default(),
                || false,
                |_, _| panic!("unexpected fetch")
            ),
            Err(Error::State)
        ));
    }
    Ok(())
}

#[test]
fn mandatory_roles_probe_errors_and_size_bounds_fail_closed() -> Test {
    let r = Repo::language()?;
    for missing in [
        "metadata/1.root.json",
        "metadata/timestamp.json",
        "metadata/1.snapshot.json",
        "metadata/1.targets.json",
    ] {
        let result = download::preview(
            &r.online(V1),
            ResolutionLimits::default(),
            || false,
            |p, n| {
                if p == missing {
                    Ok(None)
                } else {
                    r.fetch(p, n)
                }
            },
        );
        assert!(matches!(result, Err(Error::Response)));
    }
    let read = |oversized: bool| {
        download::preview(
            &r.online(V1),
            ResolutionLimits::default(),
            || false,
            |p, n| {
                if p == "metadata/2.root.json" {
                    if oversized {
                        Ok(Some(vec![0; n + 1]))
                    } else {
                        Err(Error::Transport)
                    }
                } else {
                    r.fetch(p, n)
                }
            },
        )
    };
    assert!(matches!(read(true), Err(Error::Limit)));
    assert!(matches!(read(false), Err(Error::Transport)));
    assert!(!r.root.exists());
    Ok(())
}

#[test]
fn download_names_do_not_expand_with_file_extensions_or_custom_providers() -> Test {
    for (name, id, lang) in [
        ("rust", RUST_ID, Language::Rust),
        ("python", "talos-language-python", Language::Python),
    ] {
        assert_eq!(Language::from_name(name), Some(lang));
        assert_eq!(Language::for_id(id)?, lang);
        assert_eq!(lang.id(), id);
    }
    for name in [
        "", "rs", "py", ".py", "RUST", " python ", RUST_ID, "h", "custom",
    ] {
        assert_eq!(Language::from_name(name), None);
    }
    for name in [
        "rs", "RUST", ".py", "custom", "mjs", "h", "hpp", "ps1", "rb", "kt", "kts",
    ] {
        let bytes = portable(V1, |m| {
            m.replace("language.rust", &format!("language.{name}"))
        })?;
        let archive = crate::archive::PortableArchive::read(&bytes);
        if matches!(name, "rs" | "RUST" | ".py") {
            assert!(archive.is_err(), "{name}");
        } else {
            // These remain distinct custom declarations, never aliases for the file language.
            let archive = archive?;
            assert_eq!(archive.components().next().expect("guest").language, name);
            assert!(matches!(
                download::check_language(&archive),
                Err(Error::Identity)
            ));
        }
    }
    Ok(())
}
