use super::*;

#[test]
fn uninstall_only_removes_confirmed_payloads_and_retains_history() -> Test {
    let repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    repo.apply(Action::Install(V2))?;
    let limits = ResolutionLimits::default();
    let base = repo.base();
    let trust = fs::read(base.join("trust.json"))?;
    let versions = [V1, V2].map(|v| base.join("versions").join(v));
    let receipts = versions
        .each_ref()
        .map(|d| fs::read(d.join("receipt.json")).expect("receipt"));
    let plan = uninstall::preview(&repo.root, ID, limits, || false)?;
    assert_eq!(
        plan.bytes_to_remove,
        (archive(V1)?.len() + archive(V2)?.len()) as u64
    );
    assert_eq!(plan.versions.len(), 2);
    let token = plan.approval_digest()?;
    assert_eq!(
        token,
        uninstall::preview(&repo.root, ID, limits, || false)?.approval_digest()?
    );
    assert!(
        uninstall::apply(
            &repo.root,
            ID,
            &repo.approval(Action::Rollback)?,
            limits,
            || false
        )
        .is_err()
    );
    assert!(!repo.root.join("discovery.json").exists());
    for d in &versions {
        assert!(d.join("bundle.tbnd").is_file());
    }
    uninstall::apply(&repo.root, ID, &token, limits, || false)?;
    assert_eq!(repo.status()?.eligibility, "removed");
    assert_eq!(fs::read(base.join("trust.json"))?, trust);
    for (d, receipt) in versions.iter().zip(receipts) {
        assert!(!d.join("bundle.tbnd").exists());
        assert_eq!(fs::read(d.join("receipt.json"))?, receipt);
    }
    let policy: Value = serde_json::from_slice(&fs::read(repo.root.join("discovery.json"))?)?;
    assert_eq!(policy["exclusions"][ID], "removed");
    let record = repo.stored("selection.json")?;
    assert_eq!(record["schema_version"], 4);
    assert!(record.get("current").is_none() && record.get("previous").is_none());
    assert!(repo.apply(Action::Rollback).is_err());
    assert!(repo.apply(Action::Install(V1)).is_err());
    repo.apply(Action::Install(V2))?;
    assert_eq!(fs::read(versions[1].join("bundle.tbnd"))?, archive(V2)?);
    assert!(repo.stored("selection.json")?["previous"].is_null());
    assert!(repo.apply(Action::Rollback).is_err());
    Ok(())
}

// The stopped child leaves exactly the durable prefix that a fresh process must inspect.
#[test]
fn uninstall_interruption_requires_a_fresh_preview() -> Test {
    const STEP: &str = "TALOS_I375_STEP";
    let limits = ResolutionLimits::default();
    if let Ok(step) = std::env::var(STEP) {
        let root = PathBuf::from(std::env::var_os("TALOS_I375_STORE").ok_or("store")?);
        let token = std::env::var("TALOS_I375_APPROVAL")?;
        let base = root.join(ID);
        let exists = |v: &str| base.join("versions").join(v).join("bundle.tbnd").exists();
        uninstall::apply(&root, ID, &token, limits, || {
            let stop = match step.as_str() {
                "policy-staged" => root.join("discovery.pending").exists(),
                "policy" => root.join("discovery.json").exists(),
                "record-staged" => base.join("selection.pending").exists(),
                "record" => fs::read(base.join("selection.json"))
                    .ok()
                    .is_some_and(|b| b.starts_with(br#"{"schema_version":4,"#)),
                "first" => !exists(V1),
                _ => false,
            };
            if stop {
                std::process::exit(27);
            }
            false
        })?;
        if step == "last" {
            std::process::exit(27);
        }
        return Err("missed interruption".into());
    }
    for step in [
        "policy-staged",
        "policy",
        "record-staged",
        "record",
        "first",
        "last",
    ] {
        let repo = two_versions()?;
        let token = approval(&repo)?;
        let result = std::process::Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "signed::tests::uninstall_tests::uninstall_interruption_requires_a_fresh_preview",
            ])
            .env(STEP, step)
            .env("TALOS_I375_STORE", &repo.root)
            .env("TALOS_I375_APPROVAL", &token)
            .output()?;
        assert_eq!(result.status.code(), Some(27), "{step} {result:?}");
        let selected = matches!(step, "policy-staged" | "policy" | "record-staged");
        assert_eq!(
            repo.status()?.eligibility,
            if selected { "eligible" } else { "removed" }
        );
        if step.ends_with("-staged") {
            let path = if step == "policy-staged" {
                repo.root.join("discovery.pending")
            } else {
                repo.base().join("selection.pending")
            };
            let pending = fs::read(&path)?;
            assert!(approval(&repo).is_err());
            assert!(remove(&repo, &token).is_err());
            assert_eq!(fs::read(&path)?, pending);
            fs::rename(path, repo.root.with_file_name("inspected"))?;
        }
        let preview = uninstall::preview(&repo.root, ID, limits, || false)?;
        let count = match step {
            "first" => 1,
            "last" => 0,
            _ => 2,
        };
        assert_eq!(preview.versions.iter().filter(|v| v.present).count(), count);
        let next = preview.approval_digest()?;
        if step != "policy-staged" {
            assert_ne!(next, token);
            assert!(matches!(remove(&repo, &token), Err(Error::Consent)));
        }
        remove(&repo, &next)?;
        assert_eq!(
            uninstall::preview(&repo.root, ID, limits, || false)?.bytes_to_remove,
            0
        );
        let before = discovery_tests::capture(&repo.root)?;
        remove(&repo, &approval(&repo)?)?;
        assert_eq!(discovery_tests::capture(&repo.root)?, before);
    }
    Ok(())
}

fn two_versions() -> Test<Repo> {
    let r = Repo::new()?;
    r.apply(Action::Install(V1))?;
    r.apply(Action::Install(V2))?;
    Ok(r)
}

fn approval(r: &Repo) -> Result<String> {
    uninstall::preview(&r.root, ID, ResolutionLimits::default(), || false)?.approval_digest()
}

fn remove(r: &Repo, token: &str) -> Result<()> {
    uninstall::apply(&r.root, ID, token, ResolutionLimits::default(), || false)
}

fn require_stale_consent(r: &Repo, token: &str, step: &str) {
    match remove(r, token) {
        Err(Error::Consent) => {}
        Err(Error::Io(e)) => panic!("{step}: stale approval returned I/O {:?}", e.kind()),
        Err(Error::Busy) => panic!("{step}: stale approval returned Busy"),
        Err(Error::Cancelled) => panic!("{step}: stale approval returned Cancelled"),
        Err(Error::Interrupted { .. }) => panic!("{step}: stale approval returned Interrupted"),
        Err(Error::State) => panic!("{step}: stale approval returned State"),
        Err(_) => panic!("{step}: unexpected error instead of Consent"),
        Ok(()) => panic!("{step}: stale approval accepted"),
    }
}

#[cfg(unix)]
#[test]
fn retained_install_reader() -> Test {
    retained_copy("install.lock", true)
}

#[cfg(unix)]
#[test]
fn retained_install_writer() -> Test {
    retained_copy("install.lock", false)
}

#[cfg(unix)]
#[test]
fn retained_receipt_reader() -> Test {
    retained_copy(&format!("versions/{V2}/receipt.json"), true)
}

#[cfg(unix)]
#[test]
fn retained_receipt_writer() -> Test {
    retained_copy(&format!("versions/{V2}/receipt.json"), false)
}

#[cfg(unix)]
fn retained_copy(relative: &str, shared: bool) -> Test {
    let r = two_versions()?;
    let stale = approval(&r)?;
    r.apply(Action::Rollback)?;
    let current = approval(&r)?;
    assert_ne!(stale, current);
    let before = discovery_tests::capture(&r.root)?;
    let path = r.base().join(relative);
    let owner = if shared {
        local::shared_lock(&path)?
    } else {
        local::exclusive_lock(&path)?
    };
    local::lock_tests::with_passive_copy(&path, owner, || -> Test {
        require_stale_consent(&r, &stale, relative);
        assert_eq!(before, discovery_tests::capture(&r.root)?);
        remove(&r, &current)?;
        assert_eq!(r.status()?.eligibility, "removed");
        Ok(())
    })
}

#[test]
fn uninstall_cancellation_before_and_after_each_commit_preserves_recoverability() -> Test {
    let limits = ResolutionLimits::default();
    for step in ["pending", "policy", "selection", "one"] {
        let repo = two_versions()?;
        let base = repo.base();
        let token = approval(&repo)?;
        let state = discovery_tests::capture(&repo.root)?;
        let result = uninstall::apply(&repo.root, ID, &token, limits, || match step {
            "pending" => repo.root.join("discovery.pending").exists(),
            "policy" => repo.root.join("discovery.json").exists(),
            "selection" => base.join("selection.pending").exists(),
            _ => !base.join("versions").join(V1).join("bundle.tbnd").exists(),
        });
        if step == "pending" {
            assert!(matches!(result, Err(Error::Cancelled)));
            assert_eq!(discovery_tests::capture(&repo.root)?, state);
        } else {
            assert!(
                matches!(result, Err(Error::Interrupted {removed, ..}) if removed == usize::from(step == "one"))
            );
            require_stale_consent(&repo, &token, step);
        }
        assert!(!base.join("selection.pending").exists());
        assert!(!repo.root.join("discovery.pending").exists());
        remove(&repo, &approval(&repo)?)?;
        assert_eq!(repo.status()?.eligibility, "removed");
    }
    Ok(())
}

#[test]
fn uninstall_final_commit_is_not_overridden_by_late_cancellation() -> Test {
    let r = two_versions()?;
    let last = r.base().join("versions").join(V2).join("bundle.tbnd");
    uninstall::apply(
        &r.root,
        ID,
        &approval(&r)?,
        ResolutionLimits::default(),
        || !last.exists(),
    )?;
    assert_eq!(r.status()?.eligibility, "removed");
    Ok(())
}

#[test]
fn uninstall_repeating_completed_cleanup_never_stages_a_policy() -> Test {
    let r = two_versions()?;
    remove(&r, &approval(&r)?)?;
    let current = discovery_tests::capture(&r.root)?;
    let pending = r.root.join("discovery.pending");
    uninstall::apply(
        &r.root,
        ID,
        &approval(&r)?,
        ResolutionLimits::default(),
        || pending.exists(),
    )?;
    assert_eq!(current, discovery_tests::capture(&r.root)?);
    Ok(())
}

fn excluded(r: &Repo) -> Test {
    let req = policy::Request {
        root: &r.root,
        id: ID,
        exclusion: Some(discovery::Exclusion::Removed),
    };
    let limits = ResolutionLimits::default();
    let token = policy::preview(&req, limits, || false)?.approval_digest()?;
    policy::apply(&req, &token, limits, || false)?;
    Ok(())
}

#[test]
fn a_prior_exclusion_still_requires_a_successful_writer_recheck() -> Test {
    let r = two_versions()?;
    let old = approval(&r)?;
    excluded(&r)?;
    let token = approval(&r)?;
    assert!(matches!(remove(&r, &old), Err(Error::Consent)));
    let pending = r.root.join("discovery.pending");
    let policy = r.root.join("discovery.json");
    let before = discovery_tests::capture(&r.base())?;
    fs::write(&pending, b"other operator")?;
    assert!(matches!(remove(&r, &token), Err(Error::PolicyPending)));
    assert_eq!(fs::read(&pending)?, b"other operator");
    fs::remove_file(&pending)?;
    let choice = br#"{"schema_version":1,"exclusions":{"other":"disabled"}}"#;
    let limits = ResolutionLimits::default();
    let result = uninstall::apply(&r.root, ID, &token, limits, || {
        if pending.exists() {
            fs::write(&policy, choice).expect("concurrent policy change");
        }
        false
    });
    assert!(matches!(result, Err(Error::Consent)));
    assert_eq!(fs::read(&policy)?, choice);
    assert!(!pending.exists());
    excluded(&r)?;
    let token = approval(&r)?;
    let result = uninstall::apply(&r.root, ID, &token, limits, || {
        // Simulate a filesystem failure when releasing the no-change writer slot.
        if pending.is_file() {
            fs::rename(&pending, r.root.with_file_name("moved")).expect("move writer");
            fs::create_dir(&pending).expect("prevent unlink");
        }
        false
    });
    assert!(matches!(result, Err(Error::Io(_))), "{result:?}");
    assert!(pending.is_dir());
    assert_eq!(before, discovery_tests::capture(&r.base())?);
    fs::remove_dir(&pending)?;
    let original = fs::read(&policy)?;
    remove(&r, &token)?;
    assert_eq!(original, fs::read(&policy)?);
    Ok(())
}

#[test]
fn writers_are_mutually_exclusive_and_approval_binds_the_entire_operation() -> Test {
    let r = two_versions()?;
    let token = approval(&r)?;
    let limits = ResolutionLimits::default();
    let state = discovery_tests::capture(&r.root)?;
    let other = two_versions()?;
    let before = discovery_tests::capture(&other.root)?;
    assert!(matches!(remove(&other, &token), Err(Error::Consent)));
    assert_eq!(before, discovery_tests::capture(&other.root)?);
    let policy = policy::Request {
        root: &r.root,
        id: ID,
        exclusion: Some(discovery::Exclusion::Removed),
    };
    for invalid in [
        String::new(),
        "0".repeat(64),
        r.approval(Action::Install(V2))?,
        policy::preview(&policy, limits, || false)?.approval_digest()?,
    ] {
        assert!(matches!(remove(&r, &invalid), Err(Error::Consent)));
    }
    assert!(matches!(
        policy::apply(&policy, &token, limits, || false),
        Err(Error::Consent)
    ));
    assert!(matches!(
        uninstall::preview(&r.root, ID, limits, || true),
        Err(Error::Cancelled)
    ));
    let expired = ResolutionLimits {
        timeout: std::time::Duration::ZERO,
    };
    assert!(matches!(
        uninstall::apply(&r.root, ID, &token, expired, || false),
        Err(Error::Cancelled)
    ));
    let lock = local::lock(&r.root, ID)?;
    assert!(matches!(approval(&r), Err(Error::Busy)));
    assert!(matches!(remove(&r, &token), Err(Error::Busy)));
    assert!(matches!(r.apply(Action::Install(V2)), Err(Error::Busy)));
    assert!(matches!(r.apply(Action::Rollback), Err(Error::Busy)));
    drop(lock);
    assert_eq!(state, discovery_tests::capture(&r.root)?);
    r.apply(Action::Rollback)?;
    let rolled_back = discovery_tests::capture(&r.root)?;
    assert!(matches!(remove(&r, &token), Err(Error::Consent)));
    assert_eq!(rolled_back, discovery_tests::capture(&r.root)?);
    Ok(())
}

fn preserved(r: &Repo, token: &str) -> Test {
    let before = discovery_tests::capture(&r.root)?;
    assert!(approval(r).is_err());
    assert!(remove(r, token).is_err());
    assert_eq!(before, discovery_tests::capture(&r.root)?);
    Ok(())
}

#[test]
fn uninstall_rejects_missing_foreign_and_interrupted_data_without_writes() -> Test {
    let r = Repo::new()?;
    let dummy = "0".repeat(64);
    assert!(approval(&r).is_err() && remove(&r, &dummy).is_err());
    assert!(!r.root.exists());
    let base = r.base();
    local::mkdir(&base)?;
    fs::write(base.join("install.lock"), [])?;
    fs::write(base.join("custom"), b"unmanaged")?;
    preserved(&r, &dummy)?;
    let r = two_versions()?;
    let token = approval(&r)?;
    let base = r.base();
    let versions = base.join("versions");
    let first = versions.join(V1);
    let second = versions.join(V2);
    for path in [
        base.join("trust.json"),
        base.join("selection.json"),
        base.join("install.lock"),
        first.join("receipt.json"),
        first.join("bundle.tbnd"),
        second.join("bundle.tbnd"),
    ] {
        let old = fs::read(&path)?;
        fs::remove_file(&path)?;
        preserved(&r, &token)?;
        fs::write(&path, b"corrupt")?;
        preserved(&r, &token)?;
        fs::write(path, old)?;
    }
    for path in [
        base.join("selection.pending"),
        base.join("trust.pending"),
        base.join("stage"),
        base.join("foreign"),
        first.join("notes.txt"),
        versions.join("0.1.09"),
    ] {
        local::mkdir(&path)?;
        preserved(&r, &token)?;
        fs::remove_dir(&path)?;
    }
    for n in 0..63 {
        local::mkdir(&versions.join(format!("1.0.{n}")))?;
    }
    assert!(matches!(approval(&r), Err(Error::Limit)));
    preserved(&r, &token)
}

#[test]
fn a_receipt_cannot_claim_an_unobserved_root_or_signer() -> Test {
    let r = two_versions()?;
    let token = approval(&r)?;
    let path = r.base().join("versions").join(V1).join("receipt.json");
    let bytes = fs::read(&path)?;
    for (field, value) in [
        ("pin", json!("0".repeat(64))),
        ("root_version", json!(2)),
        ("root_sha256", json!("0".repeat(64))),
        ("signers", json!([key_id(&r.keys[1])])),
    ] {
        let mut receipt: Value = serde_json::from_slice(&bytes)?;
        receipt[field] = value;
        let receipt: store::Receipt = serde_json::from_value(receipt)?;
        fs::write(&path, local::encode(&receipt)?)?;
        assert!(approval(&r).is_err(), "unexpectedly allowed {field}");
        preserved(&r, &token)?;
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn uninstall_rejects_links_special_files_and_public_subdirectories() -> Test {
    use std::os::unix::{
        fs::{PermissionsExt, symlink},
        net::UnixListener,
    };
    let r = two_versions()?;
    let token = approval(&r)?;
    let version = r.base().join("versions").join(V1);
    let payload = version.join("bundle.tbnd");
    fs::set_permissions(&version, fs::Permissions::from_mode(0o755))?;
    preserved(&r, &token)?;
    fs::set_permissions(&version, fs::Permissions::from_mode(0o700))?;
    let original = r.root.with_file_name("outside");
    fs::rename(&payload, &original)?;
    symlink(&original, &payload)?;
    preserved(&r, &token)?;
    fs::remove_file(&payload)?;
    fs::hard_link(&original, &payload)?;
    preserved(&r, &token)?;
    fs::remove_file(&payload)?;
    let short = r.root.with_file_name("s");
    let _listener = UnixListener::bind(&short)?;
    fs::rename(short, &payload)?;
    assert!(approval(&r).is_err() && remove(&r, &token).is_err());
    assert!(payload.exists());
    assert_eq!(fs::read(original)?, archive(V1)?);
    Ok(())
}

#[test]
fn withdrawn_and_expired_evidence_allows_only_offline_removal() -> Test {
    for expired in [true, false] {
        let mut r = two_versions()?;
        let stale = approval(&r)?;
        let path = r.base().join("trust.json");
        if expired {
            let mut state: Trust = serde_json::from_slice(&fs::read(&path)?)?;
            let mut time = r.body("timestamp.json")?;
            time["expires"] = json!(PAST);
            for index in [2, 1] {
                state.advance(Envelope::parse(
                    &sign(&time, &[&r.keys[index]]),
                    "timestamp",
                )?)?;
                fs::write(&path, local::encode(&state)?)?;
                if index == 2 {
                    preserved(&r, &stale)?;
                }
            }
            assert_eq!(r.status()?.eligibility, "expired");
        } else {
            r.targets = json!({});
            r.chain(2, 2, 2)?;
            assert!(matches!(
                r.apply(Action::Install(V2)),
                Err(Error::Ineligible)
            ));
            assert_eq!(r.status()?.eligibility, "withdrawn");
        }
        fs::rename(&r.source, r.root.with_file_name("offline"))?;
        let trust = fs::read(&path)?;
        assert!(matches!(remove(&r, &stale), Err(Error::Consent)));
        remove(&r, &approval(&r)?)?;
        assert_eq!(fs::read(&path)?, trust);
        assert_eq!(r.status()?.eligibility, "removed");
        assert!(
            !r.base()
                .join("versions")
                .join(V2)
                .join("bundle.tbnd")
                .exists()
        );
    }
    Ok(())
}

#[test]
fn reinstall_keeps_release_identity_after_rollback_removal_and_rotation() -> Test {
    let mut r = two_versions()?;
    r.apply(Action::Rollback)?;
    let action = Action::Install(V2);
    let old = r.approval(action)?;
    let limits = ResolutionLimits::default();
    remove(&r, &approval(&r)?)?;
    let last = r.stored("selection.json")?;
    let path = r.base().join("versions").join(V2);
    let receipt = fs::read(path.join("receipt.json"))?;
    assert!(matches!(
        apply(&r.request(action), &old, limits, || false),
        Err(Error::Consent)
    ));
    let targets = r.targets.clone();
    r.add(V2, "portable", &archive(V1)?)?;
    r.chain(2, 2, 2)?;
    assert!(matches!(r.apply(action), Err(Error::Conflict)));
    assert_eq!(r.stored("selection.json")?, last);
    assert!(!path.join("bundle.tbnd").exists());
    r.targets = targets;
    r.chain(1, 1, 1)?;
    assert!(matches!(r.apply(action), Err(Error::Replay)));
    r.keys[3] = key();
    r.write("2.root.json", &sign(&r.root_role(2), &[&r.keys[0]]))?;
    r.chain(3, 3, 3)?;
    r.apply(action)?;
    assert_eq!(r.stored("selection.json")?["current"]["root_version"], 2);
    assert_eq!(fs::read(path.join("receipt.json"))?, receipt);
    assert_eq!(r.status()?.eligibility, "eligible");
    assert!(matches!(r.apply(Action::Rollback), Err(Error::Downgrade)));
    remove(&r, &approval(&r)?)?;
    Ok(())
}

#[test]
fn malformed_removal_is_never_an_empty_store() -> Test {
    let r = two_versions()?;
    remove(&r, &approval(&r)?)?;
    let token = approval(&r)?;
    let file = r.base().join("selection.json");
    let raw = fs::read_to_string(&file)?;
    for corrupt in [
        raw.replace("\"schema_version\":4", "\"schema_version\":5"),
        raw.replace("\"last\":", "\"previous\":null,\"last\":"),
        raw.replace(&r.pin, &"0".repeat(64)),
    ] {
        fs::write(&file, corrupt)?;
        preserved(&r, &token)?;
        assert!(r.status().is_err());
        assert!(r.apply(Action::Install(V1)).is_err());
    }
    Ok(())
}

#[test]
fn uninstall_checks_receipt_history_against_both_selected_slots() -> Test {
    let r = Repo::new()?;
    r.write("2.root.json", &sign(&r.root_role(2), &[&r.keys[0]]))?;
    r.apply(Action::Install(V1))?;
    r.apply(Action::Install(V2))?;
    let token = approval(&r)?;
    let path = r.base().join("selection.json");
    let original = r.stored("selection.json")?;
    for slot in ["current", "previous"] {
        let mut altered = original.clone();
        // Independently plausible, but the immutable receipt was issued later.
        altered[slot]["root_version"] = json!(1);
        altered[slot]["root_sha256"] = json!(&r.pin);
        let record: Record = serde_json::from_value(altered)?;
        fs::write(&path, local::encode(&record)?)?;
        assert!(matches!(approval(&r), Err(Error::Conflict)), "{slot}");
        preserved(&r, &token)?;
    }
    Ok(())
}
