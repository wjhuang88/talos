//! A portable install must leave the complete removal inventory inspectable.
use super::*;
use discovery_tests::capture;

fn retain(base: &Path, count: usize) -> Test {
    let versions = base.join("versions");
    let mut receipt: store::Receipt =
        serde_json::from_slice(&fs::read(versions.join(V1).join("receipt.json"))?)?;
    for i in 0..count {
        receipt.release.custom.version = format!("0.0.{i}");
        let path = versions.join(receipt.version());
        local::mkdir(&path)?;
        fs::write(path.join("receipt.json"), local::encode(&receipt)?)?;
    }
    Ok(())
}

#[test]
fn portable_history_preserves_the_last_slot_and_reuse() -> Test {
    let limits = ResolutionLimits::default();
    let mut r = Repo::new()?;
    let next = "0.1.11";
    r.add(next, "portable", &archive(next)?)?;
    r.add("0.1.12", "portable", &archive("0.1.12")?)?;
    r.chain(2, 2, 2)?;
    r.apply(Action::Install(V1))?;
    r.apply(Action::Install(V2))?;
    retain(&r.base(), store::MAX_VERSIONS - 3)?;
    let add = Action::Install("0.1.12");
    let approval = r.approval(add)?;
    r.apply(Action::Install(next))?;
    let before = capture(&r.root)?;
    assert!(matches!(r.approval(add), Err(Error::Limit)));
    assert!(matches!(r.inspect(add), Err(Error::Limit)));
    assert!(matches!(
        apply(&r.request(add), &approval, limits, || false),
        Err(Error::Limit)
    ));
    assert_eq!(before, capture(&r.root)?);
    r.apply(Action::Install(next))?;
    r.apply(Action::Rollback)?;
    r.apply(Action::Install(next))?;
    let removal = uninstall::preview(&r.root, ID, limits, || false)?;
    assert_eq!(removal.versions.len(), store::MAX_VERSIONS);
    uninstall::apply(&r.root, ID, &removal.approval_digest()?, limits, || false)?;
    let removed = capture(&r.root)?;
    assert!(matches!(r.approval(add), Err(Error::Limit)));
    assert_eq!(removed, capture(&r.root)?);
    r.apply(Action::Install(next))?;
    Ok(())
}

#[test]
fn competing_download_rechecks_capacity_before_trust_or_recovery() -> Test {
    let mut r = Repo::language()?;
    let next = "0.1.11";
    r.add_for(RUST_ID, next, "portable", &portable(next, |m| m)?)?;
    r.chain(2, 2, 2)?;
    r.install_online(V1)?;
    let base = r.root.join(RUST_ID);
    retain(&base, store::MAX_VERSIONS - 2)?;
    let approval = r.offer(next)?.approval_digest()?;
    let limits = ResolutionLimits::default();
    let mut winner = None;
    let result = download::apply(
        &r.online(next),
        &approval,
        limits,
        || false,
        |path, limit| {
            if winner.is_none() {
                // Fill the last slot during the first offer, before the writer lock.
                r.install_online(V2)?;
                fs::write(base.join("selection.pending"), b"preserve")?;
                winner = Some(capture(&r.root).expect("winning store"));
            }
            r.fetch(path, limit)
        },
    );
    assert!(matches!(result, Err(Error::Limit)), "{result:?}");
    let before = winner.expect("winner installed");
    assert_eq!(before, capture(&r.root)?);
    let mut requests = 0;
    let preview = download::preview(
        &r.online(next),
        limits,
        || false,
        |path, limit| {
            requests += 1;
            r.fetch(path, limit)
        },
    );
    assert!(matches!(preview, Err(Error::Limit)));
    assert_eq!(requests, 0);
    assert_eq!(before, capture(&r.root)?);
    fs::remove_file(base.join("selection.pending"))?;
    r.chain(3, 3, 3)?;
    r.update_trust(&r.review_refresh()?.approval_digest()?)?;
    let mut other = Repo::new()?;
    other.root.clone_from(&r.root);
    let full = capture(&base)?;
    other.apply(Action::Install(V1))?;
    assert_eq!(full, capture(&base)?);
    Ok(())
}

#[test]
fn interrupted_first_selection_still_counts_retained_receipts() -> Test {
    let r = Repo::new()?;
    r.apply(Action::Install(V1))?;
    retain(&r.base(), store::MAX_VERSIONS - 1)?;
    fs::remove_file(r.base().join("selection.json"))?;
    let before = capture(&r.root)?;
    assert!(matches!(r.approval(Action::Install(V2)), Err(Error::Limit)));
    assert_eq!(before, capture(&r.root)?);
    r.apply(Action::Install(V1))?;
    Ok(())
}

#[test]
fn overfull_portable_history_refuses_growth_and_keeps_existing_versions() -> Test {
    let r = Repo::new()?;
    r.apply(Action::Install(V1))?;
    r.apply(Action::Install(V2))?;
    retain(&r.base(), store::MAX_VERSIONS - 1)?;
    let before = capture(&r.root)?;
    assert!(matches!(
        r.approval(Action::Install("0.1.11")),
        Err(Error::Limit)
    ));
    assert!(matches!(
        uninstall::preview(&r.root, ID, ResolutionLimits::default(), || false),
        Err(Error::Limit)
    ));
    assert_eq!(before, capture(&r.root)?);
    r.apply(Action::Install(V2))?;
    r.apply(Action::Rollback)?;
    assert_eq!(r.status()?.eligibility, "eligible");
    Ok(())
}

#[test]
fn portable_history_scan_is_cancellable_and_checks_directory_entries() -> Test {
    let r = Repo::new()?;
    r.apply(Action::Install(V1))?;
    retain(&r.base(), 5)?;
    let req = r.request(Action::Install(V2));
    let before = capture(&r.root)?;
    let result = guarded(
        ResolutionLimits::default(),
        || false,
        |guard| {
            let trust = Trust::load(&r.base(), ID, guard)?.ok_or(Error::State)?;
            let prior = Record::load(&r.base(), Some(&trust), guard)?;
            let ticks = std::cell::Cell::new(0);
            let cancel = || {
                ticks.set(ticks.get() + 1);
                ticks.get() >= 3
            };
            let interruptible = Guard {
                cancelled: &cancel,
                budget: None,
                ..*guard
            };
            Record::check_history(&Intent::from(&req), prior.as_ref(), &trust, &interruptible)
        },
    );
    assert!(matches!(result, Err(Error::Cancelled)));
    assert_eq!(before, capture(&r.root)?);
    fs::write(r.base().join("versions").join("0.0.9"), b"unmanaged")?;
    let before = capture(&r.root)?;
    assert!(matches!(r.approval(Action::Install(V2)), Err(Error::Path)));
    assert_eq!(before, capture(&r.root)?);
    Ok(())
}
