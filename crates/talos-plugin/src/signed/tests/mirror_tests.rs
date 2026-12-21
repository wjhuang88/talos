//! Two independently approved bases with one trust history.
use super::*;
use download::mirror;

const OTHER: &str = "https://regional.example.org/rust/";

fn offer<'a>(r: &'a Repo, version: &'static str) -> Result<Preview<'a>> {
    let (preview, actual) = mirror::preview(
        &r.online(version),
        OTHER,
        ResolutionLimits::default(),
        || false,
        |site, path, cap| {
            assert_eq!(site, BASE);
            assert!(path.starts_with("metadata/"));
            r.fetch(path, cap)
        },
    )?;
    assert_eq!(actual, BASE);
    Ok(preview)
}

#[test]
fn approval_binds_both_origins_in_order_but_not_their_availability() -> Test {
    let r = Repo::language()?;
    let limits = ResolutionLimits::default();
    let primary = offer(&r, V1)?;
    let approval = primary.approval_digest()?;
    let json = serde_json::to_value(&primary)?;
    assert_eq!(
        json["download"]["domain"],
        "talos.language-download.mirror.v1"
    );
    assert_eq!(json["source"], BASE);
    assert_eq!(json["mirror"]["source"], OTHER);
    assert_eq!(json["proposed_selection"]["current"]["https_source"], BASE);
    assert_eq!(
        json["mirror"]["selection"]["current"]["https_source"],
        OTHER
    );
    let ordinary = r.offer(V1)?;
    let original = serde_json::to_value(&ordinary)?;
    assert!(original.get("mirror").is_none());
    assert_eq!(original["download"]["domain"], "talos.language-download.v1");
    assert_eq!(hash(&original), ordinary.approval_digest()?);
    let (secondary, actual) = mirror::preview(
        &r.online(V1),
        OTHER,
        limits,
        || false,
        |site, path, cap| {
            if site == BASE {
                return Err(Error::Unavailable);
            }
            r.fetch(path, cap)
        },
    )?;
    assert_eq!(actual, OTHER);
    assert_eq!(approval, secondary.approval_digest()?);
    for bad in [BASE, "http://untrusted.example.org/", "https://127.0.0.1/"] {
        assert!(matches!(
            mirror::preview(
                &r.online(V1),
                bad,
                limits,
                || false,
                |_, _, _| panic!("network")
            ),
            Err(Error::Endpoint)
        ));
    }
    let third = "https://different.example.org/";
    for (source, alternate, version, token) in [
        (OTHER, BASE, V1, &approval),
        (BASE, third, V1, &approval),
        (third, OTHER, V1, &approval),
        (BASE, OTHER, V2, &approval),
        (BASE, OTHER, V1, &ordinary.approval_digest()?),
    ] {
        let req = Online {
            base: source,
            ..r.online(version)
        };
        let result = mirror::apply(
            &req,
            alternate,
            token,
            limits,
            || false,
            |_, path, cap| {
                assert!(path.starts_with("metadata/"));
                r.fetch(path, cap)
            },
        );
        assert!(matches!(result, Err(Error::Consent)));
    }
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
    Ok(())
}

#[test]
fn one_switch_replays_only_the_current_prefix_and_records_the_supplier() -> Test {
    for failure in 0..11 {
        let r = Repo::language()?;
        let approval = offer(&r, V1)?.approval_digest()?;
        let mut primary = Vec::new();
        let mut alternate = Vec::new();
        let result = mirror::apply(
            &r.online(V1),
            OTHER,
            &approval,
            ResolutionLimits::default(),
            || false,
            |site, p, n| {
                if site == BASE {
                    assert!(alternate.is_empty());
                    primary.push(p.to_owned());
                    if primary.len() == failure + 1 {
                        return Err(Error::Unavailable);
                    }
                } else {
                    assert_eq!(site, OTHER);
                    alternate.push(p.to_owned());
                }
                r.fetch(p, n)
            },
        )?;
        assert_eq!(primary.len(), failure + 1);
        let start = if failure < 5 { 0 } else { 5 };
        assert_eq!(alternate.len(), 11 - start);
        assert_eq!(alternate[..primary.len() - start], primary[start..]);
        assert_eq!(result.metadata_source, OTHER);
        assert_eq!(result.target_source, Some(OTHER));
        let dir = r.root.join(RUST_ID);
        let receipt = dir.join("versions").join(V1).join("receipt.json");
        let original = fs::read(&receipt)?;
        let record: Value = serde_json::from_slice(&original)?;
        assert_eq!(record["https_source"], OTHER);
        let selection = fs::read(dir.join("selection.json"))?;
        assert_eq!(
            serde_json::from_slice::<Value>(&selection)?["current"],
            record
        );
        let cached = offer(&r, V1)?;
        assert_eq!(serde_json::to_value(&cached)?["mirror"]["cached"], true);
        let delivery = mirror::apply(
            &r.online(V1),
            OTHER,
            &cached.approval_digest()?,
            ResolutionLimits::default(),
            || false,
            |site, p, n| {
                assert_eq!(site, BASE);
                assert!(p.starts_with("metadata/"));
                r.fetch(p, n)
            },
        )?;
        assert_eq!(delivery.target_source, None);
        assert_eq!(fs::read(&receipt)?, original);
        assert_eq!(fs::read(dir.join("selection.json"))?, selection);
    }
    Ok(())
}

#[test]
fn failed_replay_never_mixes_roles_or_retries_a_second_time() -> Test {
    let r = Repo::language()?;
    let limits = ResolutionLimits::default();
    for mismatch in [
        "metadata/1.root.json",
        "metadata/2.root.json",
        "metadata/timestamp.json",
        "metadata/1.snapshot.json",
    ] {
        let mut alternate = Vec::new();
        let result = mirror::preview(
            &r.online(V1),
            OTHER,
            limits,
            || false,
            |site, p, n| {
                if site == BASE && p.ends_with("targets.json") {
                    return Err(Error::Unavailable);
                }
                if site == OTHER {
                    alternate.push(p.to_owned());
                    if p == mismatch {
                        return Ok(Some(b"changed".to_vec()));
                    }
                }
                r.fetch(p, n)
            },
        );
        assert!(matches!(result, Err(Error::Replay)));
        assert_eq!(alternate.last().map(String::as_str), Some(mismatch));
    }
    let mut routes = Vec::new();
    let result = mirror::preview(
        &r.online(V1),
        OTHER,
        limits,
        || false,
        |site, _, _| {
            routes.push(site.to_owned());
            Err(Error::Unavailable)
        },
    );
    assert!(matches!(result, Err(Error::Unavailable)));
    assert_eq!(routes, [BASE, OTHER]);
    assert!(!r.root.exists());
    Ok(())
}

#[test]
fn rejected_upgrade_retains_an_approved_withdrawal_and_releases_the_lock() -> Test {
    let mut r = Repo::language()?;
    r.install_online(V1)?;
    let dir = r.root.join(RUST_ID);
    let original = fs::read(dir.join("selection.json"))?;
    r.targets
        .as_object_mut()
        .ok_or("targets")?
        .remove(&format!("{RUST_ID}-{V1}-portable.tbnd"));
    r.chain(2, 2, 2)?;
    let limits = ResolutionLimits::default();
    let revoked = offer(&r, V1)?;
    assert!(revoked.blocked.is_some());
    let result = mirror::apply(
        &r.online(V1),
        OTHER,
        &revoked.approval_digest()?,
        limits,
        || false,
        |site, p, n| {
            assert_eq!(site, BASE);
            assert!(p.starts_with("metadata/"));
            r.fetch(p, n)
        },
    );
    assert!(matches!(result, Err(Error::Ineligible)));
    let approval = offer(&r, V2)?.approval_digest()?;
    for invalid in [false, true] {
        let result = mirror::apply(
            &r.online(V2),
            OTHER,
            &approval,
            limits,
            || false,
            |site, p, n| {
                if p.starts_with("targets/") {
                    assert_eq!(site, BASE);
                    if !invalid {
                        return Err(Error::Unavailable);
                    }
                    return Ok(Some(vec![0; n]));
                }
                if site == OTHER && p.ends_with("targets.json") {
                    return Ok(None);
                }
                r.fetch(p, n)
            },
        );
        assert!(matches!(result, Err(Error::Replay | Error::Integrity)));
        assert_eq!(fs::read(dir.join("selection.json"))?, original);
        assert_eq!(
            status(&r.root, RUST_ID, limits, || false)?.eligibility,
            "withdrawn"
        );
        assert!(!dir.join("versions").join(V2).exists());
    }
    r.install_online(V2)?;
    Ok(())
}

#[test]
fn reuse_and_reinstall_record_only_the_supplier_of_the_bytes() -> Test {
    let r = Repo::language()?;
    let limits = ResolutionLimits::default();
    let local = Request {
        id: RUST_ID,
        ..r.request(Action::Install(V1))
    };
    apply(
        &local,
        &preview(&local, limits, || false)?.approval_digest()?,
        limits,
        || false,
    )?;
    let base = r.root.join(RUST_ID);
    let receipt = base.join("versions").join(V1).join("receipt.json");
    let original = fs::read(&receipt)?;
    let selected = fs::read(base.join("selection.json"))?;
    let cached = offer(&r, V1)?.approval_digest()?;
    let install = |token: &str, expect_file: bool| {
        mirror::apply(
            &r.online(V1),
            OTHER,
            token,
            limits,
            || false,
            |site, p, n| {
                if site == BASE {
                    return Err(Error::Unavailable);
                }
                assert!(expect_file || p.starts_with("metadata/"));
                r.fetch(p, n)
            },
        )
    };
    assert_eq!(install(&cached, false)?.target_source, None);
    assert_eq!(fs::read(base.join("selection.json"))?, selected);
    let remove = uninstall::preview(&r.root, RUST_ID, limits, || false)?.approval_digest()?;
    uninstall::apply(&r.root, RUST_ID, &remove, limits, || false)?;
    let policy = fs::read(r.root.join("discovery.json"))?;
    assert!(matches!(install(&cached, false), Err(Error::Consent)));
    let cold = offer(&r, V1)?.approval_digest()?;
    assert_eq!(install(&cold, true)?.target_source, Some(OTHER));
    assert_eq!(fs::read(&receipt)?, original);
    assert_eq!(fs::read(r.root.join("discovery.json"))?, policy);
    let current: Value = serde_json::from_slice(&fs::read(base.join("selection.json"))?)?;
    assert_eq!(current["current"]["https_source"], OTHER);
    assert_eq!(current["current"]["schema_version"], 3);
    assert_eq!(
        install(&offer(&r, V1)?.approval_digest()?, false)?.target_source,
        None
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(base.join("selection.json"))?)?,
        current
    );
    Ok(())
}

#[test]
fn cache_changes_after_the_last_inspection_require_new_consent() -> Test {
    let r = Repo::language()?;
    r.install_online(V1)?;
    r.install_online(V2)?;
    let limits = ResolutionLimits::default();
    let rollback = Request {
        id: RUST_ID,
        ..r.request(Action::Rollback)
    };
    apply(
        &rollback,
        &preview(&rollback, limits, || false)?.approval_digest()?,
        limits,
        || false,
    )?;
    let base = r.root.join(RUST_ID);
    let original = fs::read(base.join("selection.json"))?;
    let file = base.join("versions").join(V2).join("bundle.tbnd");
    let saved = r.source.join("saved.tbnd");
    for cached in [true, false] {
        let result = guarded(
            limits,
            || false,
            |guard| {
                let _lock = local::lock(&r.root, RUST_ID)?;
                let req = Intent {
                    root: &r.root,
                    id: RUST_ID,
                    pin: &r.pin,
                    source: Origin::Https(BASE),
                    mirror: Some(OTHER),
                    action: Action::Install(V2),
                };
                let mut fetch = |p: &str, n: usize| {
                    assert!(p.starts_with("metadata/"), "unapproved payload request");
                    r.fetch(p, n)
                };
                let mut repo = Repository::Https(&mut fetch);
                let plan = plan_with(&req, &mut repo, guard)?;
                assert_eq!(plan.preview.mirror.as_ref().expect("pair").cached, cached);
                if cached {
                    fs::rename(&file, &saved)?;
                } else {
                    fs::rename(&saved, &file)?;
                }
                commit_plan(&req, &mut repo, guard, plan, &base, None, || Ok(()))
            },
        );
        assert!(matches!(result, Err(Error::Consent)), "{result:?}");
        assert_eq!(fs::read(base.join("selection.json"))?, original);
    }
    Ok(())
}

#[test]
fn a_retained_conflict_still_allows_approval_of_a_signed_withdrawal() -> Test {
    let mut r = Repo::language()?;
    let limits = ResolutionLimits::default();
    r.install_online(V1)?;
    r.install_online(V2)?;
    let rollback = Request {
        id: RUST_ID,
        ..r.request(Action::Rollback)
    };
    apply(
        &rollback,
        &preview(&rollback, limits, || false)?.approval_digest()?,
        limits,
        || false,
    )?;
    let selected = r.root.join(RUST_ID).join("selection.json");
    let before = fs::read(&selected)?;
    r.targets = json!({});
    r.add_for(RUST_ID, V2, "portable", b"reissued with different bytes")?;
    r.chain(2, 2, 2)?;
    let blocked = offer(&r, V2)?;
    assert!(blocked.blocked.is_some());
    assert!(blocked.proposed_selection.is_none());
    let result = mirror::apply(
        &r.online(V2),
        OTHER,
        &blocked.approval_digest()?,
        limits,
        || false,
        |site, p, n| {
            assert_eq!(site, BASE);
            assert!(p.starts_with("metadata/"));
            r.fetch(p, n)
        },
    );
    assert!(matches!(result, Err(Error::Conflict)));
    assert_eq!(fs::read(selected)?, before);
    assert_eq!(
        status(&r.root, RUST_ID, limits, || false)?.eligibility,
        "withdrawn"
    );
    Ok(())
}

#[test]
fn a_parallel_first_install_wins_even_during_replay() -> Test {
    let r = Repo::language()?;
    let approval = offer(&r, V1)?.approval_digest()?;
    let mut round = 0;
    let mut winner = None;
    let dir = r.root.join(RUST_ID);
    let result = mirror::apply(
        &r.online(V1),
        OTHER,
        &approval,
        ResolutionLimits::default(),
        || false,
        |site, p, n| {
            assert!(p.starts_with("metadata/"));
            if site == BASE && p == "metadata/1.root.json" {
                round += 1;
            }
            if round == 2 && site == BASE && p.ends_with("timestamp.json") {
                return Err(Error::Unavailable);
            }
            if site == OTHER && p == "metadata/1.root.json" {
                r.install_online(V2)?;
                winner = Some(fs::read(dir.join("selection.json"))?);
            }
            r.fetch(p, n)
        },
    );
    assert!(
        matches!(result, Err(Error::Busy | Error::Consent)),
        "{result:?}"
    );
    assert_eq!(
        fs::read(dir.join("selection.json"))?,
        winner.expect("parallel writer")
    );
    assert!(!dir.join("versions").join(V1).exists());
    Ok(())
}
