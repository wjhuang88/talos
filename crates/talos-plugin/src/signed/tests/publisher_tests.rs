//! Exercise the shipping path with a disposable signed store.
use super::*;

fn observe(repo: &Repo, id: &str) -> Result<Value> {
    let report = publisher::inspect(&repo.root, id, ResolutionLimits::default(), || false)?;
    serde_json::to_value(report).map_err(|_| Error::State)
}

#[test]
fn shipping_view_is_path_free_and_never_recognizes_a_name() -> Test {
    let r = Repo::language()?;
    assert!(observe(&r, RUST_ID).is_err());
    assert!(!r.root.exists());
    r.install_online(V1)?;
    let before = discovery_tests::capture(&r.root)?;
    for id in [
        "rust",
        "TALOS-LANGUAGE-RUST",
        "talos-language-rust ",
        ID,
        "../rust",
    ] {
        assert!(matches!(observe(&r, id), Err(Error::Identity)));
    }
    let file = portable(V1, |m| m)?;
    assert_eq!(
        observe(&r, RUST_ID)?,
        json!({
            "language":"rust", "bundle_id":RUST_ID, "component_id":RUST_ID, "version":V1,
            "capability":"language.rust", "capability_version":"1.0.0", "carrier":"wasm",
            "abi":2, "target":"portable", "initial_root_sha256":r.pin, "archive_bytes":file.len(),
            "archive_sha256":digest(&file), "module_sha256":digest(&module()?),
            "earliest_expiry":FUTURE, "comparison":"no_record"
        })
    );
    assert_eq!(before, discovery_tests::capture(&r.root)?);
    Ok(())
}

fn check(repo: &Repo, lang: Language, records: &[(&str, &publisher::Report)]) -> Result<Value> {
    let report = with_budget(
        ResolutionLimits::default(),
        || false,
        |guard| publisher::with_test_records(&repo.root, lang, records, guard),
    )?;
    serde_json::to_value(report).map_err(|_| Error::State)
}

#[test]
fn same_bytes_under_another_root_and_same_guest_in_another_release() -> Test {
    let mut r = Repo::language()?;
    let other = Repo::language()?;
    let rust = Language::Rust;
    r.install_online(V1)?;
    other.install_online(V1)?;
    let approved = publisher::inspect(&r.root, RUST_ID, ResolutionLimits::default(), || false)?;
    let pin = r.pin.clone();
    let records = [(pin.as_str(), &approved)];
    let before = discovery_tests::capture(&other.root)?;
    let foreign = check(&other, rust, &records)?;
    assert_eq!(foreign["comparison"], "different_root");
    assert!(foreign.get("publisher").is_none());
    let original = check(&r, rust, &records)?;
    assert_eq!(original["archive_sha256"], foreign["archive_sha256"]);
    assert_eq!(original["comparison"], "exact_match");
    assert_eq!(original["publisher"], "test-author");
    assert_eq!(before, discovery_tests::capture(&other.root)?);
    assert!(check(&r, rust, &[records[0], (&other.pin, &approved)]).is_err());

    let retired = std::mem::replace(&mut r.keys[0], key());
    let new = sign(&r.root_role(2), &[&retired, &r.keys[0]]);
    r.write("2.root.json", &new)?;
    r.chain(2, 2, 2)?;
    r.install_online(V1)?;
    assert_eq!(check(&r, rust, &records)?, original);
    assert_eq!(
        check(&r, rust, &[(&digest(&new), &approved)])?["comparison"],
        "different_root"
    );
    r.install_online(V2)?;
    let later = check(&r, rust, &records)?;
    assert_eq!(later["module_sha256"], original["module_sha256"]);
    assert_ne!(later["archive_sha256"], original["archive_sha256"]);
    assert_eq!(later["comparison"], "different_release");
    assert!(later.get("publisher").is_none());
    Ok(())
}

#[test]
fn one_language_can_be_excluded_without_hiding_the_other() -> Test {
    let r = Repo::language()?;
    let mut other = Repo::new()?;
    let limits = ResolutionLimits::default();
    let rust = Language::Rust;
    let python = Language::Python;
    r.install_online(V1)?;
    other.targets = json!({});
    other.add_for(
        python.id(),
        V1,
        "portable",
        &portable(V1, |m| m.replace("rust", "python"))?,
    )?;
    other.chain(1, 1, 1)?;
    let req = Request {
        root: &r.root,
        id: python.id(),
        ..other.request(Action::Install(V1))
    };
    apply(
        &req,
        &preview(&req, limits, || false)?.approval_digest()?,
        limits,
        || false,
    )?;
    let first = publisher::inspect(&r.root, rust.id(), limits, || false)?;
    let second = publisher::inspect(&r.root, python.id(), limits, || false)?;
    let a = (r.pin.as_str(), &first);
    let b = (other.pin.as_str(), &second);
    for (excluded, eligible, pins) in [(rust, python, [a, b]), (python, rust, [b, a])] {
        let path = r.root.join(policy::NAME);
        assert!(check(&r, eligible, &[a, (a.0, &second)]).is_err());
        assert_eq!(check(&r, eligible, &pins[..1])?["comparison"], "no_record");
        assert_eq!(check(&r, excluded, &pins)?["comparison"], "exact_match");
        for choice in ["removed", "disabled"] {
            fs::write(
                &path,
                json!({"schema_version":1,"exclusions":{(excluded.id()):choice}}).to_string(),
            )?;
            assert!(check(&r, excluded, &pins).is_err());
            assert_eq!(check(&r, eligible, &pins)?["comparison"], "exact_match");
        }
        fs::remove_file(path)?;
    }
    Ok(())
}

#[test]
fn ineligible_or_unverifiable_evidence_suppresses_a_known_match() -> Test {
    let mut r = Repo::language()?;
    r.install_online(V1)?;
    let limits = ResolutionLimits::default();
    let rust = Language::Rust;
    let reference = publisher::inspect(&r.root, RUST_ID, limits, || false)?;
    let pin = r.pin.clone();
    let records = [(pin.as_str(), &reference)];
    let base = r.root.join(RUST_ID);
    let path = base.join("trust.json");
    let original = fs::read(&path)?;
    let mut trust: Value = serde_json::from_slice(&original)?;
    let mut timestamp = r.body("timestamp.json")?;
    timestamp["expires"] = json!(PAST);
    timestamp["version"] = json!(2);
    trust["timestamp"] = serde_json::from_slice(&sign(&timestamp, &[&r.keys[1]]))?;
    fs::write(
        &path,
        local::encode(&serde_json::from_value::<Trust>(trust)?)?,
    )?;
    assert!(check(&r, rust, &records).is_err());
    fs::write(&path, &original)?;
    let foreign = Repo::language()?;
    foreign.install_online(V1)?;
    fs::copy(foreign.root.join(RUST_ID).join("trust.json"), &path)?;
    assert!(check(&r, rust, &records).is_err());
    fs::write(&path, original)?;
    let pending = base.join("selection.pending");
    fs::write(&pending, b"pending")?;
    assert!(check(&r, rust, &records).is_err());
    fs::remove_file(pending)?;
    r.targets = json!({});
    r.chain(2, 2, 2)?;
    assert!(matches!(r.install_online(V1), Err(Error::Ineligible)));
    assert!(check(&r, rust, &records).is_err());
    let token = uninstall::preview(&r.root, RUST_ID, limits, || false)?.approval_digest()?;
    uninstall::apply(&r.root, RUST_ID, &token, limits, || false)?;
    assert!(check(&r, rust, &records).is_err());
    Ok(())
}

#[test]
fn refuse_cancellation_exhausted_budgets_and_mid_scan_changes() -> Test {
    use discovery::Budget;
    let r = Repo::language()?;
    r.install_online(V1)?;
    let limits = ResolutionLimits::default();
    let rust = Language::Rust;
    let reference = publisher::inspect(&r.root, RUST_ID, limits, || false)?;
    let records = [(r.pin.as_str(), &reference)];
    let before = discovery_tests::capture(&r.root)?;
    let ticks = std::cell::Cell::new(0);
    let result = publisher::inspect(&r.root, RUST_ID, limits, || {
        ticks.set(ticks.get() + 1);
        ticks.get() >= 20
    });
    assert!(matches!(result, Err(Error::Cancelled)));
    let run = |budget| {
        guarded(
            limits,
            || false,
            |guard| {
                let metered = Guard {
                    budget: Some(budget),
                    ..*guard
                };
                publisher::with_test_records(&r.root, rust, &records, &metered)
            },
        )
    };
    assert!(run(Budget::new(1, discovery::MAX_EXPANDED)).is_err());
    assert!(run(Budget::new(discovery::MAX_READ, 1)).is_err());
    assert_eq!(before, discovery_tests::capture(&r.root)?);
    let base = r.root.join(RUST_ID);
    let dir = base.join("versions").join(V1);
    for path in [
        dir.join("bundle.tbnd"),
        dir.join("receipt.json"),
        base.join("selection.json"),
        base.join("trust.json"),
        r.root.join(policy::NAME),
    ] {
        let initial = fs::read(&path).ok();
        let mut budget = Budget::new(discovery::MAX_READ, discovery::MAX_EXPANDED);
        let file = path.clone();
        let root = r.root.clone();
        budget.after_sources = Some(Box::new(move || {
            assert!(matches!(local::lock(&root, RUST_ID), Err(Error::Busy)));
            fs::write(&file, b"changed").expect("competing change");
        }));
        assert!(run(budget).is_err());
        assert_eq!(fs::read(&path)?, b"changed");
        if let Some(bytes) = initial {
            fs::write(path, bytes)?;
        } else {
            fs::remove_file(path)?;
        }
    }
    assert_eq!(before, discovery_tests::capture(&r.root)?);
    Ok(())
}

#[test]
fn same_version_substitution_and_a_signed_component_collision() -> Test {
    let mut r = Repo::language()?;
    let limits = ResolutionLimits::default();
    let rust = Language::Rust;
    r.install_online(V1)?;
    let reference = publisher::inspect(&r.root, RUST_ID, limits, || false)?;
    let pin = r.pin.clone();
    let records = [(pin.as_str(), &reference)];

    // A separate store can encounter a different signed file on first use.
    let original = std::mem::replace(&mut r.root, r.source.with_file_name("second"));
    let changed = portable(V1, |m| format!("{m}\n"))?;
    r.add_for(RUST_ID, V1, "portable", &changed)?;
    r.chain(2, 2, 2)?;
    r.install_online(V1)?;
    let result = check(&r, rust, &records)?;
    assert_eq!(result["version"], V1);
    assert_eq!(result["module_sha256"], digest(&module()?));
    assert_eq!(result["comparison"], "different_release");
    assert!(result.get("publisher").is_none());

    r.root = original;
    let mut other = Repo::new()?;
    other.add(
        V1,
        "portable",
        &portable(V1, |m| m.replacen(RUST_ID, ID, 1))?,
    )?;
    other.chain(1, 1, 1)?;
    let req = Request {
        root: &r.root,
        ..other.request(Action::Install(V1))
    };
    apply(
        &req,
        &preview(&req, limits, || false)?.approval_digest()?,
        limits,
        || false,
    )?;
    let inventory = discovery::inspect(&r.root, None, || false);
    assert!(inventory.issues.is_empty());
    assert!(
        inventory
            .rows
            .iter()
            .any(|row| row.bundle_id.as_deref() == Some(RUST_ID) && row.conflict == Some(true))
    );
    assert!(check(&r, rust, &records).is_err());
    Ok(())
}
