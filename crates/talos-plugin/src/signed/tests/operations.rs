use super::*;
use std::{cell::Cell, process::Command, time::Duration};

#[test]
fn rejection_or_cancellation_before_approval_leaves_no_store() -> Test {
    let repo = Repo::new()?;
    let a = Action::Install(V1);
    let request = repo.request(a);
    let limits = ResolutionLimits::default();
    let approval = repo.approval(a)?;
    let other = repo.root.with_file_name("other");
    let wrong = "0".repeat(64);
    assert!(matches!(
        verify(
            &Request {
                pin: &wrong,
                ..request
            },
            limits,
            || false
        ),
        Err(Error::Pin)
    ));
    for req in [
        Request {
            root: &other,
            ..request
        },
        repo.request(Action::Install(V2)),
        repo.request(Action::Rollback),
    ] {
        assert!(matches!(
            apply(&req, &approval, limits, || false),
            Err(Error::Consent)
        ));
    }
    for bad in ["", "yes", &wrong] {
        assert!(matches!(
            apply(&request, bad, limits, || false),
            Err(Error::Consent)
        ));
    }
    assert!(matches!(
        apply(&request, &approval, limits, || true),
        Err(Error::Cancelled)
    ));
    assert!(matches!(
        apply(
            &request,
            &approval,
            ResolutionLimits {
                timeout: Duration::ZERO
            },
            || false
        ),
        Err(Error::Cancelled)
    ));
    repo.chain(2, 1, 1)?;
    assert!(matches!(
        apply(&request, &approval, limits, || false),
        Err(Error::Consent)
    ));
    assert!(!repo.root.exists() && !other.exists());
    Ok(())
}

#[test]
fn initial_install_preserves_unmanaged_files_before_and_after_preview() -> Test {
    for name in [
        "stage/bundle.tbnd",
        "stage/bundle.zip",
        "stage/receipt.json",
        "selection.pending",
        "trust.pending",
        "install.lock",
        "keep.txt",
    ] {
        let repo = Repo::new()?;
        let action = Action::Install(V1);
        let approval = repo.approval(action)?;
        let file = repo.base().join(name);
        local::mkdir(file.parent().ok_or("file parent")?)?;
        fs::write(&file, b"operator data")?;
        assert!(repo.inspect(action).is_err(), "{name}");
        assert!(repo.approval(action).is_err(), "{name}");
        assert!(
            apply(
                &repo.request(action),
                &approval,
                ResolutionLimits::default(),
                || false
            )
            .is_err()
        );
        assert_eq!(fs::read(&file)?, b"operator data");
        assert!(!repo.base().join("trust.json").exists());
        if name != "install.lock" {
            assert!(!repo.base().join("install.lock").exists());
        }
    }
    Ok(())
}

#[test]
fn initial_install_rechecks_directory_under_lock() -> Test {
    let repo = Repo::new()?;
    let action = Action::Install(V1);
    let approval = repo.approval(action)?;
    let file = repo.base().join("trust.pending");
    let injected = Cell::new(false);
    let result = apply(
        &repo.request(action),
        &approval,
        ResolutionLimits::default(),
        || {
            if !injected.get() && repo.base().join("install.lock").exists() {
                fs::write(&file, b"operator data").expect("fixture");
                injected.set(true);
            }
            false
        },
    );
    assert!(injected.get());
    assert!(result.is_err());
    assert_eq!(fs::read(file)?, b"operator data");
    assert!(!repo.base().join("trust.json").exists());
    Ok(())
}

#[test]
fn interrupted_initial_record_resumes_only_an_exact_prefix() -> Test {
    for keep in [0, 23, usize::MAX] {
        let repo = Repo::new()?;
        let action = Action::Install(V1);
        let approval = repo.approval(action)?;
        let limits = ResolutionLimits::default();
        let start = guarded(
            limits,
            || false,
            |g| Ok(plan(&repo.request(action), g)?.progress.start),
        )?;
        let bytes = local::encode(&start)?;
        let pending = repo
            .base()
            .join(format!(".talos-init-v1-{}", digest(&bytes)));
        let interrupted = apply(&repo.request(action), &approval, limits, || {
            pending.metadata().is_ok_and(|m| m.len() > 0)
        });
        assert!(matches!(interrupted, Err(Error::Cancelled)));
        assert!(!repo.base().join("trust.json").exists());
        assert_eq!(fs::read(&pending)?, bytes);
        assert_eq!(repo.status()?.eligibility, "unselected");
        fs::write(&pending, b"foreign")?;
        assert!(matches!(repo.approval(action), Err(Error::Unmanaged)));
        assert!(matches!(
            apply(&repo.request(action), &approval, limits, || false),
            Err(Error::Unmanaged)
        ));
        assert_eq!(fs::read(&pending)?, b"foreign");
        fs::write(&pending, &bytes[..keep.min(bytes.len())])?;
        repo.apply(action)?;
        assert!(!pending.exists());
        assert_eq!(repo.status()?.eligibility, "eligible");
    }
    Ok(())
}

#[test]
fn changing_the_source_under_lock_invalidates_the_preview() -> Test {
    let repo = Repo::new()?;
    let a = Action::Install(V1);
    let approval = repo.approval(a)?;
    let changed = Cell::new(false);
    let result = apply(
        &repo.request(a),
        &approval,
        ResolutionLimits::default(),
        || {
            if !changed.get() && repo.base().join("install.lock").exists() {
                repo.chain(2, 1, 1).expect("new timestamp");
                changed.set(true);
            }
            false
        },
    );
    assert!(changed.get());
    assert!(matches!(result, Err(Error::Consent)));
    assert!(!repo.base().join("trust.json").exists());
    Ok(())
}

#[test]
fn failed_tbnd_preserves_withdrawal_and_forbids_replay() -> Test {
    let mut repo = Repo::new()?;
    let first = Action::Install(V1);
    let upgrade = Action::Install(V2);
    repo.apply(first)?;
    repo.targets
        .as_object_mut()
        .ok_or("index")?
        .remove(&format!("{ID}-{V1}-portable.tbnd"));
    let path = repo.add(V2, "portable", &archive(V2)?)?;
    repo.chain(2, 2, 2)?;
    let approval = repo.inspect(upgrade)?.approval_digest()?;
    let mut changed = fs::read(&path)?;
    changed[0] ^= 1;
    fs::write(&path, changed)?;
    assert!(matches!(repo.inspect(upgrade), Err(Error::Integrity)));
    assert_eq!(repo.status()?.eligibility, "eligible");
    assert!(matches!(
        apply(
            &repo.request(upgrade),
            &approval,
            ResolutionLimits::default(),
            || false
        ),
        Err(Error::Integrity)
    ));
    assert_eq!(repo.status()?.eligibility, "withdrawn");
    assert_eq!(
        repo.stored("selection.json")?["current"]["release"]["custom"]["version"],
        V1
    );
    repo.chain(1, 1, 1)?;
    assert!(matches!(repo.inspect(first), Err(Error::Replay)));
    repo.chain(2, 2, 2)?;
    fs::write(path, archive(V2)?)?;
    repo.apply(upgrade)?;
    assert!(matches!(
        repo.apply(Action::Rollback),
        Err(Error::Ineligible)
    ));
    assert_eq!(repo.status()?.eligibility, "eligible");
    Ok(())
}

#[test]
fn valid_native_archive_cannot_enter_the_signed_language_store() -> Test {
    let Some(triple) = super::super::target::host() else {
        return Ok(());
    };
    let mut repo = Repo::new()?;
    let native = crate::archive::native_fixture(triple, ID, V2);
    repo.targets = json!({});
    let file = repo.add(V2, triple, &native)?;
    repo.chain(1, 1, 1)?;
    crate::archive::inspect_native(&file, triple, || false)?;
    // The legacy blocked message is part of the schema 2 consent digest.
    assert_eq!(
        preview(
            &repo.request(Action::Install(V2)),
            ResolutionLimits::default(),
            || false
        )?
        .blocked
        .as_deref(),
        Some("only portable language TBND files can be installed")
    );
    assert!(matches!(
        repo.inspect(Action::Install(V2)),
        Err(Error::Unsupported)
    ));
    repo.targets = json!({});
    repo.add(V2, "portable", &native)?;
    repo.chain(1, 1, 1)?;
    assert!(matches!(
        repo.inspect(Action::Install(V2)),
        Err(Error::Archive)
    ));
    assert!(!repo.root.exists());
    Ok(())
}

#[test]
fn mismatched_manifest_bad_carrier_and_corrupt_prior_version() -> Test {
    let mut repo = Repo::new()?;
    repo.add(V1, "portable", &archive(V2)?)?;
    repo.chain(1, 1, 1)?;
    assert!(matches!(
        repo.inspect(Action::Install(V1)),
        Err(Error::Identity)
    ));
    repo.add(V1, "portable", b"PK\x03\x04old ZIP")?;
    repo.chain(1, 1, 1)?;
    assert!(matches!(
        repo.inspect(Action::Install(V1)),
        Err(Error::Archive)
    ));
    repo.add(V1, "portable", &archive(V1)?)?;
    repo.chain(1, 1, 1)?;
    repo.apply(Action::Install(V1))?;
    repo.apply(Action::Install(V2))?;
    fs::write(
        repo.base().join("versions").join(V1).join("bundle.tbnd"),
        [1],
    )?;
    assert!(matches!(
        repo.apply(Action::Rollback),
        Err(Error::Integrity)
    ));
    assert_eq!(repo.status()?.eligibility, "eligible");
    Ok(())
}

#[test]
fn paths_denied_without_a_write() -> Test {
    let repo = Repo::new()?;
    let req = repo.request(Action::Install(V1));
    let bad = repo.source.join("..").join("mirror");
    for request in [
        Request {
            source: &bad,
            ..req
        },
        Request {
            root: &repo.source,
            ..req
        },
        Request {
            source: Path::new("relative"),
            ..req
        },
    ] {
        assert!(matches!(
            verify(&request, ResolutionLimits::default(), || false),
            Err(Error::Path)
        ));
    }
    for id in [
        "A", "con", "aux", "lpt0", "com9", "..", "a/b", "a:b", "a\\b",
    ] {
        assert!(matches!(
            status(&repo.root, id, ResolutionLimits::default(), || false),
            Err(Error::Identity)
        ));
    }
    assert!(!repo.root.exists());
    Ok(())
}

#[cfg(unix)]
#[test]
fn links_sockets_and_public_roots_are_rejected() -> Test {
    use std::os::unix::{
        fs::{PermissionsExt, symlink},
        net::UnixListener,
    };
    let repo = Repo::new()?;
    let action = Action::Install(V1);
    fs::create_dir(&repo.root)?;
    fs::set_permissions(&repo.root, fs::Permissions::from_mode(0o755))?;
    assert!(matches!(repo.inspect(action), Err(Error::Path)));
    fs::set_permissions(&repo.root, fs::Permissions::from_mode(0o700))?;
    let alias = repo.root.with_file_name("alias");
    symlink(&repo.source, &alias)?;
    assert!(matches!(
        verify(
            &Request {
                source: &alias,
                ..repo.request(action)
            },
            ResolutionLimits::default(),
            || false
        ),
        Err(Error::Path)
    ));
    let path = repo.metadata("timestamp.json");
    let original = repo.metadata("original");
    fs::rename(&path, &original)?;
    symlink(&original, &path)?;
    assert!(matches!(repo.inspect(action), Err(Error::Path)));
    fs::remove_file(&path)?;
    // macOS has a short socket path limit. Exercise the same file gate at
    // the top of the fixture instead of binding at a deep metadata path.
    let special = repo.root.with_file_name("s");
    let socket = UnixListener::bind(&special)?;
    assert!(matches!(local::file(&special), Err(Error::Path)));
    drop(socket);
    fs::remove_file(&special)?;
    fs::hard_link(&original, &path)?;
    assert!(matches!(repo.inspect(action), Err(Error::Path)));
    fs::remove_file(&path)?;
    fs::rename(&original, &path)?;
    repo.apply(action)?;
    for dir in [
        &repo.root,
        &repo.base(),
        &repo.base().join("versions").join(V1),
    ] {
        assert_eq!(dir.metadata()?.permissions().mode() & 0o777, 0o700);
    }
    let stage = repo.base().join("stage");
    symlink(&repo.source, &stage)?;
    assert!(matches!(repo.apply(action), Err(Error::Path)));
    assert!(path.exists());
    Ok(())
}

#[test]
fn competing_writers_and_mid_copy_cancellation() -> Test {
    let repo = Repo::new()?;
    let a = Action::Install(V1);
    let lock = local::lock(&repo.root, ID)?;
    assert!(matches!(repo.apply(a), Err(Error::Busy)));
    drop(lock);
    let approval = repo.approval(a)?;
    std::thread::scope(|scope| {
        let write = || {
            apply(
                &repo.request(a),
                &approval,
                ResolutionLimits::default(),
                || false,
            )
        };
        let other = scope.spawn(write);
        let outcomes = [write(), other.join().expect("installer thread")];
        assert_eq!(
            outcomes.iter().filter(|r| r.is_ok()).count(),
            1,
            "{outcomes:?}"
        );
        assert!(
            outcomes
                .iter()
                .any(|r| matches!(r, Err(Error::Busy | Error::Consent)))
        );
    });
    let upgrade = Action::Install(V2);
    let cancelled = apply(
        &repo.request(upgrade),
        &repo.approval(upgrade)?,
        ResolutionLimits::default(),
        || repo.base().join("stage/bundle.tbnd").exists(),
    );
    assert!(matches!(cancelled, Err(Error::Cancelled)));
    assert_eq!(
        repo.stored("selection.json")?["current"]["release"]["custom"]["version"],
        V1
    );
    repo.apply(upgrade)?;
    assert!(!repo.base().join("stage").exists());
    Ok(())
}

#[test]
fn interruption_around_version_and_selection_renames() -> Test {
    const STEP: &str = "TALOS_I366_TEST_STEP";
    // The child exits without unwinding, leaving files exactly as the next
    // process would find them. The test hooks use only public cancellation.
    if let Ok(step) = std::env::var(STEP) {
        let root = PathBuf::from(std::env::var("TALOS_I366_TEST_ROOT")?);
        let source = root.with_file_name("mirror");
        let pin = std::env::var("TALOS_I366_TEST_PIN")?;
        let req = Request {
            root: &root,
            source: &source,
            id: ID,
            pin: &pin,
            action: Action::Install(V2),
        };
        let approval = std::env::var("TALOS_I366_TEST_DIGEST")?;
        let base = root.join(ID);
        apply(&req, &approval, ResolutionLimits::default(), || {
            let stop = match step.as_str() {
                "stage" => base
                    .join("stage/receipt.json")
                    .metadata()
                    .is_ok_and(|m| m.len() > 0),
                "version" => base.join("versions").join(V2).exists(),
                "selection" => base
                    .join("selection.pending")
                    .metadata()
                    .is_ok_and(|m| m.len() > 0),
                _ => false,
            };
            if stop {
                std::process::exit(24)
            }
            false
        })?;
        if step == "published" {
            std::process::exit(24)
        }
        return Err("interruption point was not reached".into());
    }
    for step in ["stage", "version", "selection", "published"] {
        let repo = Repo::new()?;
        repo.apply(Action::Install(V1))?;
        let upgrade = Action::Install(V2);
        let result = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "signed::tests::operations::interruption_around_version_and_selection_renames",
            ])
            .env(STEP, step)
            .env("TALOS_I366_TEST_ROOT", &repo.root)
            .env("TALOS_I366_TEST_PIN", &repo.pin)
            .env("TALOS_I366_TEST_DIGEST", repo.approval(upgrade)?)
            .output()?;
        assert_eq!(result.status.code(), Some(24), "{step} {result:?}");
        assert_eq!(repo.status()?.eligibility, "eligible");
        let selected = repo.stored("selection.json")?;
        assert_eq!(
            selected["current"]["release"]["custom"]["version"],
            if step == "published" { V2 } else { V1 }
        );
        repo.apply(upgrade)?;
        assert!(!repo.base().join("selection.pending").exists());
        assert!(!repo.base().join("stage").exists());
        repo.apply(Action::Rollback)?;
        assert_eq!(repo.status()?.eligibility, "eligible");
    }
    Ok(())
}

#[cfg(windows)]
#[test]
fn windows_reparse_points_and_open_selection_handles() -> Test {
    use std::os::windows::fs::OpenOptionsExt;
    let repo = Repo::new()?;
    let alias = repo.root.with_file_name("junction");
    let created = Command::new("cmd.exe")
        .args(["/D", "/C", "mklink", "/J"])
        .arg(&alias)
        .arg(&repo.source)
        .output()?;
    assert!(created.status.success(), "{created:?}");
    let request = repo.request(Action::Install(V1));
    assert!(matches!(
        verify(
            &Request {
                source: &alias,
                ..request
            },
            ResolutionLimits::default(),
            || false
        ),
        Err(Error::Path)
    ));
    fs::remove_dir(alias)?;
    repo.apply(Action::Install(V1))?;
    let selection = repo.base().join("selection.json");
    let old = fs::read(&selection)?;
    let handle = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&selection)?;
    // Some Windows filesystems support POSIX replacement while a reader
    // holds the original. Otherwise preserve the original and retry.
    if let Err(error) = repo.apply(Action::Install(V2)) {
        assert!(matches!(error, Error::Io(_)));
        assert_eq!(fs::read(&selection)?, old);
    }
    drop(handle);
    repo.apply(Action::Install(V2))?;
    assert_eq!(repo.status()?.eligibility, "eligible");
    repo.apply(Action::Rollback)?;
    Ok(())
}

#[test]
fn preserve_old_trust_and_staging_before_any_write() -> Test {
    let repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    let next = Action::Install(V2);
    let approval = repo.approval(next)?;
    let mut trust = repo.stored("trust.json")?;
    trust["schema_version"] = json!(1);
    let old = canonical(&trust)?;
    let base = repo.base();
    fs::write(base.join("trust.json"), &old)?;
    let stage = base.join("stage");
    local::mkdir(&stage)?;
    fs::write(stage.join("bundle.zip"), b"original")?;
    fs::write(stage.join("receipt.json"), b"preserve")?;
    let selection = fs::read(base.join("selection.json"))?;
    assert!(matches!(repo.status(), Err(Error::State)));
    assert!(matches!(
        apply(
            &repo.request(next),
            &approval,
            ResolutionLimits::default(),
            || false
        ),
        Err(Error::State)
    ));
    assert_eq!(fs::read(base.join("trust.json"))?, old);
    assert_eq!(fs::read(base.join("selection.json"))?, selection);
    assert_eq!(fs::read(stage.join("bundle.zip"))?, b"original");
    assert_eq!(fs::read(stage.join("receipt.json"))?, b"preserve");
    Ok(())
}
