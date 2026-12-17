//! No production record, mutable allowlist or caller-selected trust.
use super::*;
use discovery::Exclusion;
use std::cell::Cell;

const SECOND: &str = "https://regional.example.org/rust/";
fn limits() -> ResolutionLimits {
    ResolutionLimits::default()
}
fn record(r: &Repo) -> Test<publisher::Record> {
    let bytes = portable(V1, |m| m)?;
    Ok(publisher::Record {
        sites: &[BASE, SECOND],
        publisher: "test-author",
        initial_root_sha256: r.pin.clone(),
        release: publisher::Release {
            language: Language::Rust,
            bundle_id: RUST_ID,
            component_id: RUST_ID.into(),
            version: V1.into(),
            capability: "language.rust".into(),
            capability_version: "1.0.0",
            carrier: "wasm",
            abi: 2,
            target: "portable".into(),
            archive_bytes: bytes.len(),
            archive_sha256: digest(&bytes),
            module_sha256: digest(&module()?),
        },
    })
}

fn lookup(r: &Repo, records: &[publisher::Record]) -> Result<Option<demand::Offer>> {
    with_budget(
        limits(),
        || false,
        |guard| Ok(demand::inspect_with(&r.root, Language::Rust, &[], records, guard)?.offer),
    )
}

fn offer(r: &Repo) -> Test<demand::Offer> {
    lookup(r, &[record(r)?])?.ok_or_else(|| Error::Consent.into())
}

fn review(r: &Repo) -> Test<demand::Review> {
    Ok(offer(r)?.review(
        limits(),
        || false,
        |site, path, limit| {
            assert_eq!(site, BASE);
            assert!(path.starts_with("metadata/"));
            r.fetch(path, limit)
        },
    )?)
}

fn edit(r: &Repo, language: Language, exclusion: Option<Exclusion>) -> Result<()> {
    let req = policy::Request {
        root: &r.root,
        id: language.id(),
        exclusion,
    };
    let preview = policy::preview(&req, limits(), || false)?;
    policy::apply(&req, &preview.approval_digest()?, limits(), || false)
}

#[test]
fn no_production_record_and_only_clean_absence_can_offer() -> Test {
    let r = Repo::language()?;
    assert!(
        demand::inspect(&r.root, Language::Rust, &[], limits(), || false)?
            .offer
            .is_none()
    );
    let records = [record(&r)?];
    assert!(lookup(&r, &records)?.is_some());
    assert!(!r.root.exists());
    let sources = [discovery::Source::BuiltIn(RUST_ID.into())];
    let conflict = with_budget(
        limits(),
        || false,
        |g| demand::inspect_with(&r.root, Language::Rust, &sources, &records, g),
    )?;
    assert!(conflict.offer.is_none());
    edit(&r, Language::Rust, Some(Exclusion::Removed))?;
    assert!(lookup(&r, &records)?.is_none());
    edit(&r, Language::Rust, None)?;
    local::mkdir(&r.root.join("unfinished"))?;
    assert!(lookup(&r, &records)?.is_none());
    fs::remove_dir(r.root.join("unfinished"))?;
    r.install_online(V1)?;
    assert!(lookup(&r, &records)?.is_none());
    Ok(())
}

#[test]
fn lost_explicit_directory_stops_a_review_before_contacting_a_site() -> Test {
    let r = Repo::language()?;
    let dir = tempfile::tempdir()?;
    let sources = [discovery::Source::Explicit {
        directory: dir.path().canonicalize()?,
        component: "other".into(),
        version: "1.0.0".into(),
        loaded: true,
    }];
    let records = [record(&r)?];
    let choice = with_budget(
        limits(),
        || false,
        |guard| demand::inspect_with(&r.root, Language::Rust, &sources, &records, guard),
    )?
    .offer
    .ok_or(Error::Consent)?;
    dir.close()?;
    assert!(
        choice
            .review(limits(), || false, |_, _, _| panic!("network"))
            .is_err()
    );
    assert!(!r.root.exists());
    Ok(())
}

#[test]
fn regional_preview_then_fallback_does_not_run_a_guest() -> Test {
    let r = Repo::language()?;
    let mut choice = offer(&r)?;
    choice.swap_sites();
    let approved = choice.review(
        limits(),
        || false,
        |site, path, cap| {
            assert_eq!(site, SECOND);
            assert!(path.starts_with("metadata/"));
            r.fetch(path, cap)
        },
    )?;
    for expected in [RUST_ID, FUTURE, BASE, SECOND, &r.pin, &digest(&module()?)] {
        assert!(approved.details().contains(expected));
    }
    assert!(!r.root.exists());
    edit(&r, Language::Python, Some(Exclusion::Disabled))?;
    let policy = fs::read(r.root.join(policy::NAME))?;
    let mut target_requests = Vec::new();
    let source = approved.install(
        limits(),
        || false,
        |site, path, cap| {
            assert!(!r.root.join(policy::PENDING).exists());
            if path.starts_with("targets/") {
                target_requests.push(site.to_owned());
                if site == SECOND {
                    return Err(Error::Unavailable);
                }
            }
            r.fetch(path, cap)
        },
        || {
            assert!(r.root.join(policy::PENDING).is_file());
            assert!(matches!(
                edit(&r, Language::Rust, Some(Exclusion::Disabled)),
                Err(Error::PolicyPending)
            ));
            Ok(())
        },
    )?;
    assert_eq!(target_requests, [SECOND, BASE]);
    assert_eq!(source, BASE);
    assert_eq!(policy, fs::read(r.root.join(policy::NAME))?);
    assert!(!r.root.join(policy::PENDING).exists());
    assert!(r.root.join(RUST_ID).join("selection.json").exists());
    edit(&r, Language::Rust, Some(Exclusion::Disabled))?;
    assert!(lookup(&r, &[record(&r)?])?.is_none());
    Ok(())
}

#[test]
fn disable_clear_invalidates_every_network_boundary() -> Test {
    for phase in 0..3 {
        let r = Repo::language()?;
        let choice = review(&r)?;
        let revoke = || -> Result<()> {
            edit(&r, Language::Rust, Some(Exclusion::Disabled))?;
            edit(&r, Language::Rust, None)
        };
        if phase == 0 {
            revoke()?;
        }
        let mut calls = 0;
        let result = choice.install(
            limits(),
            || false,
            |_, path, cap| {
                assert!(phase != 0);
                calls += 1;
                if phase == 1 || path.starts_with("targets/") {
                    revoke()?;
                    return Err(Error::Unavailable);
                }
                r.fetch(path, cap)
            },
            || -> Result<()> { panic!("revoked") },
        );
        assert!(matches!(result, Err(Error::Consent)));
        if phase <= 1 {
            assert_eq!(calls, phase);
        }
        let base = r.root.join(RUST_ID);
        assert_eq!(base.join("trust.json").exists(), phase == 2);
        assert!(!base.join("selection.json").exists());
    }
    Ok(())
}

#[test]
fn declining_at_the_last_fence_keeps_trust_and_releases_only_owned_files() -> Test {
    for busy in [false, true] {
        let r = Repo::language()?;
        let choice = review(&r)?;
        let writer = r.root.join(policy::PENDING);
        let result = choice.install(
            limits(),
            || false,
            |_, path, cap| {
                if busy && path.starts_with("targets/") {
                    fs::write(&writer, b"other")?;
                }
                r.fetch(path, cap)
            },
            || -> Result<()> {
                assert!(!busy);
                Err(Error::Cancelled)
            },
        );
        if busy {
            assert!(matches!(result, Err(Error::PolicyPending)));
            assert_eq!(fs::read(writer)?, b"other");
        } else {
            assert!(matches!(result, Err(Error::Cancelled)));
            assert!(!writer.exists());
        }
        let base = r.root.join(RUST_ID);
        assert!(base.join("trust.json").exists());
        assert!(!base.join("selection.json").exists());
        assert!(!base.join("selection.pending").exists());
    }
    Ok(())
}

#[test]
fn disable_is_a_distinct_choice_fenced_at_rename() -> Test {
    let r = Repo::language()?;
    let change = offer(&r)?.preview_disable(limits(), || false)?;
    assert!(change.details().contains("Older clients reject"));
    assert!(!r.root.exists());
    assert!(matches!(
        change.confirm(limits(), || false, || Err::<(), _>(Error::Cancelled)),
        Err(Error::Cancelled)
    ));
    assert!(!r.root.join(policy::NAME).exists());
    assert!(!r.root.join(policy::PENDING).exists());
    let change = offer(&r)?.preview_disable(limits(), || false)?;
    struct Late<'a>(&'a Cell<bool>);
    impl Drop for Late<'_> {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let cancel = Cell::new(false);
    change.confirm(limits(), || cancel.get(), || Ok(Late(&cancel)))?;
    assert!(cancel.get());
    assert!(lookup(&r, &[record(&r)?])?.is_none());
    assert!(!r.root.join(RUST_ID).exists());
    Ok(())
}

#[test]
fn changed_offer_withdrawal_expiry_and_rollback_never_authorize_bytes() -> Test {
    for case in ["changed", "withdrawn", "expired", "rollback"] {
        let mut r = Repo::language()?;
        r.chain(2, 2, 2)?;
        let choice = review(&r)?;
        match case {
            "changed" => r.chain(3, 3, 3)?,
            "withdrawn" => {
                r.targets = json!({});
                r.chain(3, 3, 3)?;
            }
            "expired" => {
                let mut role = r.body("timestamp.json")?;
                role["expires"] = json!(PAST);
                r.write("timestamp.json", &sign(&role, &[&r.keys[1]]))?;
            }
            _ => r.chain(1, 1, 1)?,
        }
        let result = choice.install(
            limits(),
            || false,
            |_, path, cap| {
                assert!(path.starts_with("metadata/"));
                r.fetch(path, cap)
            },
            || Ok(()),
        );
        assert!(result.is_err(), "{case}");
        assert!(!r.root.exists());
    }
    Ok(())
}

#[test]
fn one_site_rejects_wrong_guest_language_and_wrong_module() -> Test {
    for wrong_language in [false, true] {
        let mut r = Repo::language()?;
        let mut entry = record(&r)?;
        entry.sites = &[BASE];
        if wrong_language {
            let bytes = portable(V1, |s| s.replace("language.rust", "language.python"))?;
            r.add_for(RUST_ID, V1, "portable", &bytes)?;
            r.chain(1, 1, 1)?;
            entry.release.archive_bytes = bytes.len();
            entry.release.archive_sha256 = digest(&bytes);
        } else {
            entry.release.module_sha256 = digest(b"unexpected");
        }
        let choice = lookup(&r, &[entry])?.ok_or(Error::Consent)?;
        let preview = choice.review(limits(), || false, |_, path, cap| r.fetch(path, cap))?;
        assert!(
            preview
                .install(
                    limits(),
                    || false,
                    |_, path, cap| r.fetch(path, cap),
                    || Ok(())
                )
                .is_err()
        );
        assert!(!r.root.join(RUST_ID).join("selection.json").exists());
    }
    Ok(())
}

#[test]
fn concurrent_first_install_and_abandoned_state_do_not_share_approval() -> Test {
    for abandoned in [false, true] {
        let r = Repo::language()?;
        let choice = review(&r)?;
        let mut snapshot = None;
        let mut inspections = 0;
        let result = choice.install(
            limits(),
            || false,
            |_, path, cap| {
                assert!(!path.starts_with("targets/"));
                if path.ends_with(".targets.json") {
                    inspections += 1;
                    if inspections == 2 {
                        if abandoned {
                            local::mkdir(&r.root.join(RUST_ID))?;
                        } else {
                            r.install_online(V2)?;
                        }
                        snapshot =
                            Some(discovery_tests::capture(&r.root).map_err(|_| Error::State)?);
                    }
                }
                r.fetch(path, cap)
            },
            || Ok(()),
        );
        assert!(result.is_err());
        assert_eq!(snapshot, Some(discovery_tests::capture(&r.root)?));
    }
    Ok(())
}

#[test]
fn publication_wins_over_late_cancellation_and_disabling() -> Test {
    let r = Repo::language()?;
    let choice = review(&r)?;
    let cancelled = Cell::new(false);
    struct Late<'a>(&'a Cell<bool>, PathBuf);
    impl Drop for Late<'_> {
        fn drop(&mut self) {
            assert!(self.1.is_file());
            self.0.set(true);
        }
    }
    let selection = r.root.join(RUST_ID).join("selection.json");
    choice.install(
        limits(),
        || cancelled.get(),
        |_, p, n| r.fetch(p, n),
        || {
            assert!(!selection.exists());
            Ok(Late(&cancelled, selection.clone()))
        },
    )?;
    assert!(cancelled.get());
    let bytes = fs::read(&selection)?;
    edit(&r, Language::Rust, Some(Exclusion::Disabled))?;
    assert_eq!(bytes, fs::read(selection)?);
    assert!(lookup(&r, &[record(&r)?])?.is_none());
    Ok(())
}
