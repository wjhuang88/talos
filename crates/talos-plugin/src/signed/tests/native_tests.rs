use super::*;
use crate::archive::{PLATFORMS, native_fixture};

pub(super) fn repository(host: &str) -> Test<Repo> {
    let mut r = Repo::new()?;
    r.targets = json!({});
    for v in [V1, V2] {
        for &(_, _, _, triple) in PLATFORMS {
            let path = r.add(v, triple, &native_fixture(triple, ID, v))?;
            // A mirror only needs the selected target locally.
            if triple != host {
                fs::remove_file(path)?;
            }
        }
    }
    r.chain(1, 1, 1)?;
    Ok(r)
}

fn consent(r: &Repo, action: Action<'static>) -> Result<String> {
    native::preview(&r.request(action), ResolutionLimits::default(), || false)?.approval_digest()
}

pub(super) fn apply_native(r: &Repo, action: Action<'static>) -> Result<()> {
    native::apply(
        &r.request(action),
        &consent(r, action)?,
        ResolutionLimits::default(),
        || false,
    )
}

#[test]
fn signed_local_native_versions_remain_inactive() -> Test {
    let Some(host) = target::host() else {
        return Ok(());
    };
    let r = repository(host)?;
    let install = Action::Install(V1);
    let req = r.request(install);
    let limits = ResolutionLimits::default();
    let verified = native::verify(&req, limits, || false)?;
    assert_eq!(verified.approval_digest()?, consent(&r, install)?);
    let data = serde_json::to_value(verified)?;
    assert_eq!(
        data["proposed_selection"]["current"]["release"]["custom"]["target"],
        host
    );
    assert_eq!(data["proposed_selection"]["schema_version"], 5);
    assert_eq!(data["proposed_selection"]["current"]["schema_version"], 5);
    assert!(r.inspect(install).is_err());
    assert!(matches!(
        native::apply(&req, &r.approval(install)?, limits, || false),
        Err(Error::Consent)
    ));
    assert!(matches!(
        apply(&req, &consent(&r, install)?, limits, || false),
        Err(Error::Consent)
    ));
    assert!(!r.root.exists());
    apply_native(&r, install)?;
    let dir = r.base().join("versions").join(V1);
    assert_eq!(
        fs::read(dir.join("bundle.tbnd"))?,
        native_fixture(host, ID, V1)
    );
    assert_eq!(fs::read_dir(dir)?.count(), 2);
    assert_eq!(r.status()?.eligibility, "eligible");
    let report = discovery::inspect(&r.root, Some(&[]), || false);
    assert!(report.issues.is_empty(), "{report:?}");
    let rows: Vec<_> = report
        .rows
        .iter()
        .filter(|v| v.bundle_id.as_deref() == Some(ID))
        .collect();
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert_eq!(row.carrier, Some("helper"));
        assert_eq!(row.eligible, Some(false));
        assert_eq!(row.loaded, Some(false));
    }
    assert!(apply_native(&r, Action::Rollback).is_err());
    apply_native(&r, Action::Install(V2))?;
    apply_native(&r, Action::Install(V2))?;
    assert!(apply_native(&r, install).is_err());
    assert!(r.apply(Action::Rollback).is_err());
    apply_native(&r, Action::Rollback)?;
    assert!(apply_native(&r, Action::Rollback).is_err());
    assert_eq!(
        r.stored("selection.json")?["current"]["release"]["custom"]["version"],
        V1
    );
    let removal = uninstall::preview(&r.root, ID, limits, || false)?;
    uninstall::apply(&r.root, ID, &removal.approval_digest()?, limits, || false)?;
    assert_eq!(r.status()?.eligibility, "removed");
    apply_native(&r, install)?;
    assert!(r.stored("selection.json")?["previous"].is_null());
    Ok(())
}

#[test]
fn interrupted_first_selection_keeps_profile_of_retained_receipt() -> Test {
    let Some(host) = target::host() else {
        return Ok(());
    };
    let mut r = repository(host)?;
    let action = Action::Install(V1);
    let path = r.base().join("versions").join(V1);
    assert!(matches!(
        native::apply(
            &r.request(action),
            &consent(&r, action)?,
            ResolutionLimits::default(),
            || path.exists()
        ),
        Err(Error::Cancelled)
    ));
    assert!(path.join("receipt.json").is_file());
    assert!(!r.base().join("selection.json").exists());
    fs::write(r.base().join("selection.pending"), b"interrupted")?;
    r.targets = json!({});
    r.add(V2, "portable", &archive(V2)?)?;
    r.chain(2, 2, 2)?;
    let before = discovery_tests::capture(&r.root)?;
    assert!(r.apply(Action::Install(V2)).is_err());
    assert_eq!(discovery_tests::capture(&r.root)?, before);
    assert!(r.approval(Action::Install(V2)).is_err());
    assert!(!r.base().join("selection.json").exists());
    assert!(!r.base().join("versions").join(V2).exists());
    r.targets = json!({});
    r.add(V1, host, &native_fixture(host, ID, V1))?;
    r.chain(3, 3, 3)?;
    let receipt = path.join("receipt.json");
    let bytes = fs::read(&receipt)?;
    let mut foreign: store::Receipt = serde_json::from_slice(&bytes)?;
    foreign.release.custom.target = PLATFORMS
        .iter()
        .map(|p| p.3)
        .find(|t| *t != host)
        .ok_or("foreign target")?
        .to_owned();
    let token = consent(&r, action)?;
    fs::write(&receipt, local::encode(&foreign)?)?;
    let before = discovery_tests::capture(&r.root)?;
    assert!(
        native::apply(
            &r.request(action),
            &token,
            ResolutionLimits::default(),
            || false
        )
        .is_err()
    );
    assert_eq!(discovery_tests::capture(&r.root)?, before);
    fs::write(&receipt, bytes)?;
    apply_native(&r, action)?;
    assert_eq!(r.status()?.eligibility, "eligible");
    Ok(())
}

#[test]
fn removal_rejects_unselected_receipts_from_another_profile() -> Test {
    let Some(host) = target::host() else {
        return Ok(());
    };
    let mut r = Repo::new()?;
    r.apply(Action::Install(V1))?;
    let portable = r.base().join("versions").join(V1);
    r.root = r.root.with_file_name("native-store");
    r.targets = json!({});
    r.add(V2, host, &native_fixture(host, ID, V2))?;
    r.chain(2, 2, 2)?;
    apply_native(&r, Action::Install(V2))?;
    let prior = r.base().join("versions").join(V1);
    fs::rename(portable, &prior)?;
    let before = discovery_tests::capture(&r.root)?;
    assert!(consent(&r, Action::Install(V2)).is_err());
    assert!(consent(&r, Action::Install("0.2.0")).is_err());
    assert!(matches!(
        uninstall::preview(&r.root, ID, ResolutionLimits::default(), || false),
        Err(Error::Conflict)
    ));
    assert_eq!(discovery_tests::capture(&r.root)?, before);
    Ok(())
}

#[test]
fn blocked_native_consent_does_not_approve_portable_trust_progress() -> Test {
    let r = Repo::new()?;
    let missing = Action::Install("9.9.9");
    let token = consent(&r, missing)?;
    assert_ne!(token, r.approval(missing)?);
    assert!(matches!(
        apply(
            &r.request(missing),
            &token,
            ResolutionLimits::default(),
            || false
        ),
        Err(Error::Consent)
    ));
    assert!(!r.root.exists());
    Ok(())
}

#[test]
fn a_native_approval_cannot_commit_twice_or_survive_different_bytes() -> Test {
    let Some(host) = target::host() else {
        return Ok(());
    };
    let mut r = repository(host)?;
    let limits = ResolutionLimits::default();
    let action = Action::Install(V1);
    let token = consent(&r, action)?;
    std::thread::scope(|scope| {
        let install = || native::apply(&r.request(action), &token, limits, || false);
        let other = scope.spawn(install);
        let results = [install(), other.join().expect("concurrent installation")];
        assert_eq!(
            results.iter().filter(|v| v.is_ok()).count(),
            1,
            "{results:?}"
        );
    });
    let before = r.stored("selection.json")?;
    let token = consent(&r, action)?;
    let original = native_fixture(host, ID, V1);
    let mut changed = original.clone();
    changed[0] ^= 1;
    let path = r.add(V1, host, &original)?;
    fs::write(path, &changed)?;
    assert!(matches!(apply_native(&r, action), Err(Error::Integrity)));
    r.add(V1, host, &changed)?;
    r.chain(2, 2, 2)?;
    assert!(matches!(
        native::apply(&r.request(action), &token, limits, || false),
        Err(Error::Consent)
    ));
    assert!(matches!(apply_native(&r, action), Err(Error::Conflict)));
    assert_eq!(r.stored("selection.json")?, before);
    assert_eq!(
        fs::read(r.base().join("versions").join(V1).join("bundle.tbnd"))?,
        original
    );
    Ok(())
}

#[test]
fn native_selection_refuses_foreign_previous_or_relabelled_receipts() -> Test {
    let Some(host) = target::host() else {
        return Ok(());
    };
    let r = repository(host)?;
    apply_native(&r, Action::Install(V1))?;
    apply_native(&r, Action::Install(V2))?;
    let other = PLATFORMS
        .iter()
        .map(|p| p.3)
        .find(|t| *t != host)
        .ok_or("foreign target")?;
    let previous = r.base().join("versions").join(V1).join("receipt.json");
    let bytes = fs::read(&previous)?;
    let mut altered: store::Receipt = serde_json::from_slice(&bytes)?;
    altered.release.hashes.sha256 = digest(b"other");
    fs::write(&previous, local::encode(&altered)?)?;
    assert!(matches!(
        consent(&r, Action::Install(V2)),
        Err(Error::Conflict)
    ));
    fs::remove_file(&previous)?;
    assert!(consent(&r, Action::Install(V2)).is_err());
    fs::write(&previous, bytes)?;
    let saved = r.stored("selection.json")?;
    for slot in ["current", "previous"] {
        for target in [other, "portable", host] {
            let mut edited = saved.clone();
            edited[slot]["release"]["custom"]["target"] = json!(target);
            if target != other {
                edited[slot]["schema_version"] = json!(2);
            }
            let record: Record = serde_json::from_value(edited)?;
            fs::write(r.base().join("selection.json"), local::encode(&record)?)?;
            assert!(r.status().is_err(), "{slot} {target}");
            assert!(consent(&r, Action::Rollback).is_err(), "{slot} {target}");
        }
    }
    Ok(())
}

#[test]
fn native_history_stays_within_the_removal_limit() -> Test {
    let Some(host) = target::host() else {
        return Ok(());
    };
    let r = repository(host)?;
    apply_native(&r, Action::Install(V1))?;
    let versions = r.base().join("versions");
    let mut receipt: store::Receipt =
        serde_json::from_slice(&fs::read(versions.join(V1).join("receipt.json"))?)?;
    for i in 1..store::MAX_VERSIONS {
        receipt.release.custom.version = format!("0.0.{i}");
        let path = versions.join(receipt.version());
        local::mkdir(&path)?;
        fs::write(path.join("receipt.json"), local::encode(&receipt)?)?;
    }
    consent(&r, Action::Install(V1))?;
    assert!(matches!(
        consent(&r, Action::Install(V2)),
        Err(Error::Limit)
    ));
    assert!(!versions.join(V2).exists());
    Ok(())
}

#[test]
fn signed_host_match_requires_consistent_archive_and_reserved_ids_stay_portable() -> Test {
    let Some(host) = target::host() else {
        return Ok(());
    };
    let mut r = repository(host)?;
    let action = Action::Install(V1);
    let limits = ResolutionLimits::default();
    for id in [
        download::Language::Rust.id(),
        download::Language::Python.id(),
    ] {
        let req = Request {
            id,
            ..r.request(action)
        };
        assert!(matches!(
            native::preview(&req, limits, || false),
            Err(Error::Identity)
        ));
    }
    let other = PLATFORMS
        .iter()
        .map(|p| p.3)
        .find(|t| *t != host)
        .ok_or("foreign target")?;
    for bad in [
        native_fixture(other, ID, V1),
        native_fixture(host, "foreign", V1),
        native_fixture(host, ID, V2),
        archive(V1)?,
    ] {
        r.add(V1, host, &bad)?;
        r.chain(1, 1, 1)?;
        assert!(native::verify(&r.request(action), limits, || false).is_err());
    }
    r.targets = json!({});
    r.add(V1, other, &native_fixture(other, ID, V1))?;
    r.chain(1, 1, 1)?;
    assert!(matches!(
        native::verify(&r.request(action), limits, || false),
        Err(Error::Ineligible)
    ));
    r.add(V1, "portable", &archive(V1)?)?;
    r.chain(1, 1, 1)?;
    assert!(native::verify(&r.request(action), limits, || false).is_err());
    assert!(!r.root.exists());
    Ok(())
}

#[test]
fn native_withdrawal_survives_missing_payload_and_forbids_rollback() -> Test {
    let Some(host) = target::host() else {
        return Ok(());
    };
    let mut r = repository(host)?;
    apply_native(&r, Action::Install(V1))?;
    apply_native(&r, Action::Install(V2))?;
    let limits = ResolutionLimits::default();
    let prior = consent(&r, Action::Rollback)?;
    let selected = r.stored("selection.json")?;
    r.targets = json!({});
    let third = "0.2.0";
    let path = r.add(third, host, &native_fixture(host, ID, third))?;
    r.chain(2, 2, 2)?;
    fs::remove_file(path)?;
    assert!(matches!(
        native::apply(&r.request(Action::Rollback), &prior, limits, || false),
        Err(Error::Consent)
    ));
    assert!(apply_native(&r, Action::Install(third)).is_err());
    assert_eq!(r.status()?.eligibility, "withdrawn");
    assert!(apply_native(&r, Action::Rollback).is_err());
    assert_eq!(r.stored("selection.json")?, selected);
    r.chain(1, 1, 1)?;
    assert!(native::verify(&r.request(Action::Install(third)), limits, || false).is_err());
    assert_eq!(r.status()?.eligibility, "withdrawn");
    Ok(())
}

#[test]
fn native_previous_file_is_required_and_never_refetched() -> Test {
    let Some(host) = target::host() else {
        return Ok(());
    };
    let r = repository(host)?;
    apply_native(&r, Action::Install(V1))?;
    apply_native(&r, Action::Install(V2))?;
    let mut time = r.body("timestamp.json")?;
    time["version"] = json!(2);
    time["expires"] = json!(PAST);
    r.write("timestamp.json", &sign(&time, &[&r.keys[1]]))?;
    assert!(matches!(
        apply_native(&r, Action::Rollback),
        Err(Error::Expired)
    ));
    r.chain(3, 1, 1)?;
    let path = r.base().join("versions").join(V1).join("bundle.tbnd");
    fs::write(&path, b"invalid")?;
    assert!(apply_native(&r, Action::Rollback).is_err());
    fs::remove_file(&path)?;
    assert!(apply_native(&r, Action::Rollback).is_err());
    assert_eq!(
        r.stored("selection.json")?["current"]["release"]["custom"]["version"],
        V2
    );
    assert!(!path.exists());
    Ok(())
}

#[test]
fn native_inventory_meters_expansion_and_keeps_collisions() -> Test {
    let Some(host) = target::host() else {
        return Ok(());
    };
    let r = repository(host)?;
    apply_native(&r, Action::Install(V1))?;
    let report = discovery::scan(
        &r.root,
        None,
        &|| false,
        discovery::Budget::new(discovery::MAX_READ, 1),
        discovery::DEADLINE,
    );
    assert!(report.issues.contains(&discovery::Issue::Budget));
    let report = discovery::inspect(
        &r.root,
        Some(&[discovery::Source::BuiltIn("beta".into())]),
        || false,
    );
    let collisions: Vec<_> = report
        .rows
        .iter()
        .filter(|row| row.component_id.as_deref() == Some("beta"))
        .collect();
    assert_eq!(collisions.len(), 2);
    assert!(collisions.iter().all(|row| row.conflict == Some(true)));
    Ok(())
}
