use super::*;
use discovery::Exclusion::{Disabled, Removed};
use policy::{Request, apply, preview};

fn approval(req: &Request<'_>) -> Result<String> {
    preview(req, ResolutionLimits::default(), || false)?.approval_digest()
}

fn disable(root: &Path) -> Request<'_> {
    Request {
        root,
        id: ID,
        exclusion: Some(Disabled),
    }
}

#[test]
fn two_ids_cannot_overwrite_each_others_choices() -> Test {
    let repo = Repo::new()?;
    let limits = ResolutionLimits::default();
    let a = disable(&repo.root);
    let b = Request {
        id: "other",
        exclusion: Some(Removed),
        ..a
    };
    let tokens = [approval(&a)?, approval(&b)?];
    let gate = std::sync::Barrier::new(2);
    let (winner, retry) = std::thread::scope(|scope| {
        let concurrent = |req: Request<'_>, i: usize| {
            gate.wait();
            apply(&req, &tokens[i], limits, || false)
        };
        let writer = scope.spawn(move || concurrent(a, 0));
        let second = concurrent(b, 1);
        let first = writer.join().expect("policy writer");
        match (first, second) {
            (Ok(()), Err(_)) => (a, b),
            (Err(_), Ok(())) => (b, a),
            results => panic!("expected exactly one commit, got {results:?}"),
        }
    });
    let path = repo.root.join("discovery.json");
    let stored = fs::read(&path)?;
    let first: Value = serde_json::from_slice(&stored)?;
    assert_eq!(first["exclusions"], json!({(winner.id):winner.exclusion}));
    assert!(!repo.root.join("discovery.pending").exists());
    let stale = &tokens[usize::from(retry.id == b.id)];
    assert!(matches!(
        apply(&retry, stale, limits, || false),
        Err(Error::Consent)
    ));
    assert_eq!(fs::read(&path)?, stored);
    apply(&retry, &approval(&retry)?, limits, || false)?;
    let finished: Value = serde_json::from_slice(&fs::read(path)?)?;
    assert_eq!(
        finished["exclusions"],
        json!({ID:"disabled","other":"removed"})
    );
    Ok(())
}

#[test]
fn cancellation_timeout_and_changed_inputs_leave_no_partial_policy() -> Test {
    use std::time::Duration;
    let repo = Repo::new()?;
    let req = disable(&repo.root);
    let limits = ResolutionLimits::default();
    let expired = ResolutionLimits {
        timeout: Duration::ZERO,
    };
    let token = approval(&req)?;
    assert!(matches!(
        preview(&req, limits, || true),
        Err(Error::Cancelled)
    ));
    assert!(matches!(
        apply(&req, &token, expired, || false),
        Err(Error::Cancelled)
    ));
    assert!(!repo.root.exists());
    let pending = repo.root.join("discovery.pending");
    let path = repo.root.join("discovery.json");
    let staged = || pending.metadata().is_ok_and(|m| m.len() != 0);
    for before_write in [true, false] {
        let cancelled = || {
            if before_write {
                pending.exists()
            } else {
                staged()
            }
        };
        assert!(matches!(
            apply(&req, &token, limits, cancelled),
            Err(Error::Cancelled)
        ));
        assert!(!path.exists() && !pending.exists());
    }
    let interrupted = apply(&req, &token, limits, || {
        assert!(!staged(), "interrupted dependency");
        false
    });
    assert!(matches!(interrupted, Err(Error::Dependency)));
    assert!(!path.exists() && !pending.exists());
    let foreign = br#"{"schema_version":1,"exclusions":{"other":"removed"}}"#;
    let changed = apply(&req, &token, limits, || {
        if staged() && !path.exists() {
            fs::write(&path, foreign).expect("manual edit");
        }
        false
    });
    assert!(matches!(changed, Err(Error::Consent)));
    assert_eq!(fs::read(&path)?, foreign);
    assert!(!pending.exists());
    let token = approval(&req)?;
    let damaged = apply(&req, &token, limits, || {
        if pending.metadata().is_ok_and(|m| m.len() > 1) {
            fs::write(&pending, b"{").expect("incomplete write");
        }
        false
    });
    assert!(matches!(damaged, Err(Error::Integrity)));
    assert_eq!(fs::read(&path)?, foreign);
    assert!(!pending.exists());
    Ok(())
}

#[test]
fn interruption_around_policy_publication() -> Test {
    const STEP: &str = "TALOS_I373_TEST_STEP";
    let limits = ResolutionLimits::default();
    // Exit without unwinding at three publication boundaries.
    if let Ok(step) = std::env::var(STEP) {
        let root = PathBuf::from(std::env::var("TALOS_I373_TEST_ROOT")?);
        let pending = root.join("discovery.pending");
        let req = disable(&root);
        apply(
            &req,
            &std::env::var("TALOS_I373_TEST_DIGEST")?,
            limits,
            || {
                if pending.metadata().is_ok_and(|m| match step.as_str() {
                    "empty" => m.len() == 0,
                    "staged" => m.len() > 0,
                    _ => false,
                }) {
                    std::process::exit(24);
                }
                false
            },
        )?;
        if step == "published" {
            std::process::exit(24)
        }
        return Err("missing publication boundary".into());
    }
    let repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    let original = |name: &str| fs::read(repo.base().join(name));
    let selection = original("selection.json")?;
    let trust = original("trust.json")?;
    let req = disable(&repo.root);
    let policy = repo.root.join("discovery.json");
    let pending = repo.root.join("discovery.pending");
    let old = br#"{"schema_version":1,"exclusions":{"other":"removed"}}"#;
    fs::write(&policy, old)?;
    for step in ["empty", "staged", "published"] {
        let token = approval(&req)?;
        let output = std::process::Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "signed::tests::policy_tests::interruption_around_policy_publication",
            ])
            .env(STEP, step)
            .env("TALOS_I373_TEST_ROOT", &repo.root)
            .env("TALOS_I373_TEST_DIGEST", &token)
            .output()?;
        assert_eq!(output.status.code(), Some(24), "{step} {output:?}");
        let report = discovery::inspect(&repo.root, None, || false);
        if step == "published" {
            assert!(report.issues.is_empty());
            assert!(!pending.exists());
            let row = report
                .rows
                .iter()
                .find(|r| r.bundle_id.as_deref() == Some(ID))
                .expect("installed");
            assert_eq!(row.evidence, discovery::Evidence::Verified);
            assert_eq!(row.exclusion, Some(Disabled));
            assert_eq!(row.eligible, Some(false));
            assert_eq!(row.loaded, None);
        } else {
            assert!(report.issues.contains(&discovery::Issue::Inventory));
            assert!(report.rows.iter().all(|row| row.eligible.is_none()));
            let abandoned = fs::read(&pending)?;
            assert_eq!(abandoned.is_empty(), step == "empty");
            assert!(matches!(
                apply(&req, &token, limits, || false),
                Err(Error::PolicyPending)
            ));
            assert_eq!(fs::read(&pending)?, abandoned);
            assert_eq!(fs::read(&policy)?, old);
            fs::rename(&pending, repo.source.join(step))?;
            assert!(
                discovery::inspect(&repo.root, None, || false)
                    .issues
                    .is_empty()
            );
        }
        assert_eq!(original("selection.json")?, selection);
        assert_eq!(original("trust.json")?, trust);
    }
    Ok(())
}

#[test]
fn refuse_invalid_ids_ambiguous_names_and_unexpected_files() -> Test {
    let repo = Repo::new()?;
    let req = disable(&repo.root);
    let token = approval(&req)?;
    for id in [
        "",
        "..",
        "a/b",
        "CON",
        "com0",
        "lpt0",
        "discovery.json",
        "A",
        &"a".repeat(65),
    ] {
        assert!(matches!(
            approval(&Request { id, ..req }),
            Err(Error::Policy)
        ));
    }
    for dir in [
        Path::new("relative"),
        &repo.root.join(".."),
        &repo.root.join("bad\nname"),
    ] {
        assert!(matches!(approval(&disable(dir)), Err(Error::Path)));
    }
    assert!(!repo.root.exists());
    local::mkdir(&repo.root)?;
    for name in [
        "DISCOVERY.JSON",
        "Discovery.pending",
        "stray",
        "not-an-id!",
        "discovery.pending",
    ] {
        let entry = repo.root.join(name);
        fs::write(&entry, b"preserve")?;
        assert!(approval(&req).is_err(), "{name}");
        assert!(apply(&req, &token, ResolutionLimits::default(), || false).is_err());
        assert_eq!(fs::read(&entry)?, b"preserve");
        assert_eq!(fs::read_dir(&repo.root)?.count(), 1);
        fs::remove_file(entry)?;
    }
    for name in ["discovery.json", "discovery.pending"] {
        let entry = repo.root.join(name);
        fs::create_dir(&entry)?;
        assert!(approval(&req).is_err());
        assert!(entry.is_dir());
        fs::remove_dir(entry)?;
    }
    Ok(())
}

#[test]
fn exclusion_and_inventory_limits_are_independent() -> Test {
    let repo = Repo::new()?;
    local::mkdir(&repo.root)?;
    let path = repo.root.join("discovery.json");
    let pending = repo.root.join("discovery.pending");
    let req = disable(&repo.root);
    let limits = ResolutionLimits::default();
    let policy = |n| {
        let entries = (0..n)
            .map(|i| (format!("p{i}"), "removed"))
            .collect::<std::collections::BTreeMap<_, _>>();
        json!({"schema_version":1, "exclusions":entries}).to_string()
    };
    let mut full = policy(63);
    full.push_str(&" ".repeat(16 * 1024 - full.len()));
    fs::write(&path, &full)?;
    let token = approval(&req)?;
    for invalid in [
        format!("{full} "),
        policy(65),
        policy(64),
        "{".into(),
        r#"{"schema_version":2,"exclusions":{}}"#.into(),
        r#"{"schema_version":1,"exclusions":{},"extra":true}"#.into(),
        r#"{"schema_version":1,"exclusions":{},"exclusions":{}}"#.into(),
        r#"{"schema_version":1,"exclusions":{"a":"removed","\u0061":"disabled"}}"#.into(),
        r#"{"schema_version":1,"exclusions":{"a":"unknown"}}"#.into(),
    ] {
        fs::write(&path, &invalid)?;
        assert!(approval(&req).is_err());
        assert!(apply(&req, &token, limits, || false).is_err());
        assert_eq!(fs::read(&path)?, invalid.as_bytes());
        assert!(!pending.exists());
    }
    fs::write(&path, &full)?;
    for i in 0..64 {
        local::mkdir(&repo.root.join(format!("item{i}")))?;
    }
    apply(&req, &token, limits, || false)?;
    let bytes = fs::read(&path)?;
    let value: Value = serde_json::from_slice(&bytes)?;
    assert_eq!(value["exclusions"].as_object().expect("map").len(), 64);
    let clear = Request {
        exclusion: None,
        ..req
    };
    let token = approval(&clear)?;
    fs::write(&pending, b"interrupted")?;
    assert!(matches!(approval(&clear), Err(Error::PolicyPending)));
    assert!(matches!(
        apply(&clear, &token, limits, || false),
        Err(Error::PolicyPending)
    ));
    assert_eq!(fs::read(&pending)?, b"interrupted");
    let report = discovery::inspect(&repo.root, None, || false);
    assert!(report.issues.contains(&discovery::Issue::Candidates) && report.rows.is_empty());
    fs::rename(&pending, repo.source.join("preserved"))?;
    local::mkdir(&repo.root.join("item64"))?;
    assert!(matches!(approval(&clear), Err(Error::Policy)));
    assert_eq!(fs::read(&path)?, bytes);
    fs::remove_dir(repo.root.join("item64"))?;
    apply(&clear, &approval(&clear)?, limits, || false)?;
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&path)?)?,
        serde_json::from_str::<Value>(&policy(63))?
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn trailing_separators_do_not_hide_a_link_or_change_the_approved_destination() -> Test {
    use std::os::unix::fs::symlink;
    let repo = Repo::new()?;
    let limits = ResolutionLimits::default();
    let target = repo.root.with_file_name("target");
    let req = disable(&repo.root);
    local::mkdir(&repo.root)?;
    let token = approval(&req)?;
    for suffix in ["/", "/.", "/./", "//./.", "///"] {
        let mut root = repo.root.clone().into_os_string();
        root.push(suffix);
        let root = PathBuf::from(root);
        let spelled = disable(&root);
        let reviewed = approval(&spelled)?;
        assert_ne!(token, reviewed);
        assert!(matches!(
            apply(&spelled, &token, limits, || false),
            Err(Error::Consent)
        ));
        fs::rename(&repo.root, &target)?;
        symlink(&target, &repo.root)?;
        assert!(matches!(approval(&spelled), Err(Error::Path)), "{suffix}");
        assert!(matches!(
            apply(&spelled, &reviewed, limits, || false),
            Err(Error::Path)
        ));
        let report = discovery::inspect(&root, None, || false);
        assert!(report.issues.contains(&discovery::Issue::Inventory));
        assert!(matches!(
            local::paths(&root, &repo.source),
            Err(Error::Path)
        ));
        assert!(matches!(
            status(&root, ID, limits, || false),
            Err(Error::Path)
        ));
        assert_eq!(fs::read_dir(&target)?.count(), 0);
        fs::remove_file(&repo.root)?;
        fs::rename(&target, &repo.root)?;
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn private_store_rejects_links_special_files_and_shared_directories() -> Test {
    use std::os::unix::{
        fs::{PermissionsExt, symlink},
        net::UnixListener,
    };
    let repo = Repo::new()?;
    let req = disable(&repo.root);
    local::mkdir(&repo.root)?;
    let file = repo.source.join("outside");
    let empty = br#"{"schema_version":1,"exclusions":{}}"#;
    fs::write(&file, empty)?;
    let alias = repo.source.join("link");
    symlink(&repo.root, &alias)?;
    assert!(matches!(approval(&disable(&alias)), Err(Error::Path)));
    for name in ["discovery.json", "discovery.pending", "item"] {
        let entry = repo.root.join(name);
        symlink(&file, &entry)?;
        assert!(approval(&req).is_err(), "{name}");
        fs::remove_file(&entry)?;
        fs::hard_link(&file, &entry)?;
        assert!(approval(&req).is_err());
        fs::remove_file(&entry)?;
        // Keep the address short even under macOS's long temporary root.
        let short = repo.root.with_file_name("s");
        let socket = UnixListener::bind(&short)?;
        fs::rename(&short, &entry)?;
        assert!(approval(&req).is_err());
        drop(socket);
        fs::remove_file(entry)?;
    }
    assert_eq!(fs::read(&file)?, empty);
    fs::set_permissions(&repo.root, fs::Permissions::from_mode(0o755))?;
    assert!(matches!(approval(&req), Err(Error::Path)));
    fs::set_permissions(&repo.root, fs::Permissions::from_mode(0o700))?;
    apply(&req, &approval(&req)?, ResolutionLimits::default(), || {
        false
    })?;
    assert_eq!(
        fs::metadata(repo.root.join("discovery.json"))?
            .permissions()
            .mode()
            & 0o077,
        0
    );
    Ok(())
}

#[cfg(windows)]
#[test]
fn open_windows_reader_preserves_complete_policy_on_replacement_or_retry() -> Test {
    use std::os::windows::fs::OpenOptionsExt;
    let repo = Repo::new()?;
    let req = disable(&repo.root);
    let limits = ResolutionLimits::default();
    apply(&req, &approval(&req)?, limits, || false)?;
    let path = repo.root.join("discovery.json");
    let before = fs::read(&path)?;
    let handle = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&path)?;
    let removed = Request {
        exclusion: Some(Removed),
        ..req
    };
    // Filesystems with POSIX replacement may publish even with an open reader.
    let result = apply(&removed, &approval(&removed)?, limits, || false);
    assert!(!repo.root.join("discovery.pending").exists());
    if let Err(error) = &result {
        assert!(matches!(error, Error::Io(_)));
        assert_eq!(fs::read(&path)?, before);
    }
    drop(handle);
    if result.is_err() {
        apply(&removed, &approval(&removed)?, limits, || false)?;
    }
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(path)?)?,
        json!({"schema_version":1,"exclusions":{ID:"removed"}})
    );
    Ok(())
}

#[test]
fn approval_binds_choice_store_and_entire_previous_document() -> Test {
    let repo = Repo::new()?;
    let limits = ResolutionLimits::default();
    let req = Request {
        root: &repo.root,
        id: ID,
        exclusion: Some(Disabled),
    };
    let token = approval(&req)?;
    let other = repo.root.with_file_name("other");
    for changed in [
        Request {
            root: &other,
            ..req
        },
        Request { id: "other", ..req },
        Request {
            exclusion: Some(Removed),
            ..req
        },
        Request {
            exclusion: None,
            ..req
        },
    ] {
        assert!(matches!(
            apply(&changed, &token, limits, || false),
            Err(Error::Consent)
        ));
    }
    assert!(!repo.root.exists() && !other.exists());
    let clear = Request {
        exclusion: None,
        ..req
    };
    apply(&clear, &approval(&clear)?, limits, || false)?;
    assert!(!repo.root.exists());
    apply(&req, &token, limits, || false)?;
    let path = repo.root.join("discovery.json");
    let prior = fs::read(&path)?;
    assert_eq!(
        serde_json::from_slice::<Value>(&prior)?,
        json!({"schema_version":1,"exclusions":{ID:"disabled"}})
    );
    let stale = approval(&clear)?;
    let concurrent =
        br#"{ "exclusions":{"other":"removed","test-languages":"disabled"}, "schema_version":1 }"#;
    fs::write(&path, concurrent)?;
    let modified = fs::metadata(&path)?.modified()?;
    assert!(matches!(
        apply(&clear, &stale, limits, || false),
        Err(Error::Consent)
    ));
    let unchanged = preview(&req, limits, || false)?;
    let rendered = serde_json::to_value(&unchanged)?;
    assert_eq!(rendered["will_write"], false);
    assert_eq!(rendered["prior_sha256"], digest(concurrent));
    assert_eq!(rendered["proposed_sha256"], digest(concurrent));
    assert!(!rendered.to_string().contains("\"other\""));
    apply(&req, &unchanged.approval_digest()?, limits, || false)?;
    assert_eq!(fs::metadata(&path)?.modified()?, modified);
    assert_eq!(fs::read(&path)?, concurrent);
    apply(&clear, &approval(&clear)?, limits, || false)?;
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&path)?)?,
        json!({"schema_version":1,"exclusions":{"other":"removed"}})
    );
    assert_eq!(fs::read_dir(&repo.root)?.count(), 1);
    Ok(())
}

#[test]
fn revision_migration_requires_a_real_change_and_preserves_unrelated_choices() -> Test {
    let r = Repo::new()?;
    let limits = ResolutionLimits::default();
    let path = r.root.join(policy::NAME);
    let rust = "talos-language-rust";
    let python = "talos-language-python";
    let edit = |id, exclusion| -> Test<Value> {
        let req = Request {
            root: &r.root,
            id,
            exclusion,
        };
        let before = fs::read(&path).ok();
        let view = preview(&req, limits, || false)?;
        let rendered = serde_json::to_value(&view)?;
        assert_eq!(fs::read(&path).ok(), before);
        apply(&req, &view.approval_digest()?, limits, || false)?;
        let after = fs::read(&path).ok();
        assert_eq!(
            rendered["proposed_sha256"],
            json!(after.as_deref().map(digest))
        );
        assert_eq!(rendered["will_write"], before != after);
        Ok(rendered)
    };
    assert_eq!(edit(rust, None)?["will_write"], false);
    assert!(!path.exists());
    let _ = edit(ID, Some(Removed))?;
    let old=br#" { "schema_version":1, "exclusions":{"talos-language-rust":"disabled","other":"removed"}} "#;
    fs::write(&path, old)?;
    assert!(edit(rust, Some(Disabled))?.get("revision").is_none());
    assert_eq!(fs::read(&path)?, old);
    let migration = edit(rust, None)?;
    assert_eq!(migration["operation"], "talos.bundle.policy.v2");
    assert_eq!(migration["revision"]["before"], 0);
    assert_eq!(migration["revision"]["after"], 1);
    assert_eq!(migration["revision"]["schema_version"], 2);
    assert!(
        migration["revision"]["migration_warning"]
            .as_str()
            .ok_or("missing warning")?
            .contains("entire")
    );
    assert!(!migration.to_string().contains(python));
    assert!(!migration.to_string().contains("\"other\""));
    let untouched = fs::read(&path)?;
    assert_eq!(edit(rust, None)?["will_write"], false);
    assert_eq!(fs::read(&path)?, untouched);
    let next = edit(python, Some(Disabled))?;
    assert!(next["revision"].get("migration_warning").is_none());
    assert_eq!(next["revision"]["after"], 1);
    assert!(edit("other", None)?.get("revision").is_none());
    assert_eq!(edit(python, Some(Removed))?["revision"]["after"], 2);
    assert_eq!(edit(python, None)?["revision"]["after"], 3);
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&path)?)?,
        json!({
            "schema_version":2,"exclusions":{},"revisions":{(rust):1,(python):3}
        })
    );
    Ok(())
}

#[test]
fn malformed_or_exhausted_revisions_never_replace_policy() -> Test {
    let r = Repo::new()?;
    let limits = ResolutionLimits::default();
    let req = Request {
        id: "talos-language-rust",
        ..disable(&r.root)
    };
    let token = approval(&req)?;
    apply(&req, &token, limits, || false)?;
    let path = r.root.join(policy::NAME);
    for invalid in [
        r#"{"schema_version":1,"exclusions":{},"revisions":null}"#,
        r#"{"schema_version":1,"exclusions":{},"revisions":{"talos-language-rust":2,"talos-language-python":0}}"#,
        r#"{"schema_version":2,"exclusions":{},"revisions":null}"#,
        r#"{"schema_version":2,"exclusions":{},"revisions":[0,1]}"#,
        r#"{"schema_version":2,"exclusions":{},"revisions":{"talos-language-rust":0}}"#,
        r#"{"schema_version":2,"exclusions":{},"revisions":{"talos-language-rust":0,"talos-language-python":0,"other":0}}"#,
        r#"{"schema_version":2,"exclusions":{},"revisions":{"talos-language-rust":0,"talos-language-\u0072ust":1,"talos-language-python":0}}"#,
        r#"{"schema_version":2,"exclusions":{},"revisions":{"talos-language-rust":-1,"talos-language-python":0}}"#,
        r#"{"schema_version":2,"exclusions":{},"revisions":{"talos-language-rust":1.0,"talos-language-python":0}}"#,
        r#"{"schema_version":2,"exclusions":{},"revisions":{"talos-language-rust":4294967296,"talos-language-python":0}}"#,
        r#"{"schema_version":2,"exclusions":{},"revisions":{"talos-language-rust":0,"talos-language-python":0},"revisions":{"talos-language-rust":0,"talos-language-python":0}}"#,
    ] {
        fs::write(&path, invalid)?;
        assert!(matches!(approval(&req), Err(Error::Policy)), "{invalid}");
        assert!(apply(&req, &token, limits, || false).is_err());
        assert_eq!(fs::read(&path)?, invalid.as_bytes());
    }
    let max=br#"{"schema_version":2,"exclusions":{},"revisions":{"talos-language-rust":4294967295,"talos-language-python":0}}"#;
    fs::write(&path, max)?;
    assert!(matches!(approval(&req), Err(Error::Policy)));
    let unchanged = Request {
        exclusion: None,
        ..req
    };
    apply(&unchanged, &approval(&unchanged)?, limits, || false)?;
    assert_eq!(fs::read(&path)?, max);
    let other = Request {
        id: "talos-language-python",
        ..req
    };
    apply(&other, &approval(&other)?, limits, || false)?;
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&path)?)?["revisions"],
        json!({"talos-language-rust":u32::MAX,"talos-language-python":1})
    );
    Ok(())
}
