//! An approved trust update must never become an installation or a bootstrap.
use super::*;
use crate::signed::refresh;

impl Repo {
    fn refresh(&self) -> refresh::Request<'_> {
        refresh::Request {
            root: &self.root,
            language: Language::Rust,
            pin: &self.pin,
            release: V2,
        }
    }

    fn metadata_only(&self, path: &str, max: usize) -> Result<Option<Vec<u8>>> {
        assert!(path.starts_with("metadata/"), "{path}");
        self.fetch(path, max)
    }

    pub(super) fn review_refresh(&self) -> Result<refresh::Preview<'_>> {
        refresh::preview(
            &self.refresh(),
            ResolutionLimits::default(),
            || false,
            |p, n| self.metadata_only(p, n),
        )
    }

    pub(super) fn update_trust(&self, approval: &str) -> Result<refresh::Preview<'_>> {
        refresh::apply(
            &self.refresh(),
            approval,
            ResolutionLimits::default(),
            || false,
            |p, n| self.metadata_only(p, n),
        )
    }
}

#[test]
fn withdrawal_is_a_successful_refresh_without_payload_or_selection_changes() -> Test {
    let mut r = Repo::language()?;
    r.install_online(V1)?;
    let base = r.root.join(RUST_ID);
    let prior = fs::read(base.join("trust.json"))?;
    let selected = fs::read(base.join("selection.json"))?;
    let archive = base.join("versions").join(V1).join("bundle.tbnd");
    let bytes = fs::read(&archive)?;
    let eligibility =
        || status(&r.root, RUST_ID, ResolutionLimits::default(), || false).map(|s| s.eligibility);
    r.targets = json!({});
    r.chain(2, 2, 2)?;
    let preview = r.review_refresh()?;
    let report = serde_json::to_value(&preview)?;
    assert_eq!(report["operation"], "refresh");
    assert_eq!(report["eligibility"], "withdrawn");
    assert_eq!(report["release"], V2);
    assert_eq!(report["verified_chain"].as_array().ok_or("chain")?.len(), 4);
    assert_eq!(eligibility()?, "eligible");
    let consent = preview.approval_digest()?;
    let install = r.offer(V2)?.approval_digest()?;
    assert!(matches!(r.update_trust(&install), Err(Error::Consent)));
    assert!(matches!(
        download::apply(
            &r.online(V2),
            &consent,
            ResolutionLimits::default(),
            || false,
            |p, n| r.metadata_only(p, n)
        ),
        Err(Error::Consent)
    ));
    assert_eq!(prior, fs::read(base.join("trust.json"))?);
    assert_eq!(report, serde_json::to_value(r.update_trust(&consent)?)?);
    assert_eq!(eligibility()?, "withdrawn");
    assert_eq!(selected, fs::read(base.join("selection.json"))?);
    assert_eq!(bytes, fs::read(archive)?);
    assert!(!base.join("versions").join(V2).exists());
    assert!(matches!(r.update_trust(&consent), Err(Error::Consent)));
    r.chain(1, 1, 1)?;
    assert!(r.review_refresh().is_err());
    Ok(())
}

#[test]
fn no_network_or_new_store_without_existing_matching_selection() -> Test {
    let r = Repo::language()?;
    let reject = |request: refresh::Request<'_>| {
        let mut attempts = 0;
        let result = refresh::preview(
            &request,
            ResolutionLimits::default(),
            || false,
            |_, _| {
                attempts += 1;
                Err(Error::Transport)
            },
        );
        assert!(result.is_err());
        assert_eq!(attempts, 0);
    };
    reject(r.refresh());
    assert!(!r.root.join(RUST_ID).exists());
    r.install_online(V1)?;
    reject(refresh::Request {
        pin: &"a".repeat(64),
        ..r.refresh()
    });
    reject(refresh::Request {
        language: Language::Python,
        ..r.refresh()
    });
    for release in ["", "0.1", "00.1.2", "0.1.0/../1.0.0", "latest"] {
        reject(refresh::Request {
            release,
            ..r.refresh()
        });
    }
    Ok(())
}

#[test]
fn changed_offer_invalid_chain_and_busy_writer_preserve_trust() -> Test {
    let r = Repo::language()?;
    r.install_online(V1)?;
    let path = r.root.join(RUST_ID).join("trust.json");
    let before = fs::read(&path)?;
    r.chain(2, 2, 2)?;
    let consent = r.review_refresh()?.approval_digest()?;
    let lock = local::lock(&r.root, RUST_ID)?;
    assert!(matches!(r.update_trust(&consent), Err(Error::Busy)));
    drop(lock);
    let limits = ResolutionLimits::default();
    let other = refresh::Request {
        release: "3.4.5",
        ..r.refresh()
    };
    assert!(matches!(
        refresh::apply(
            &other,
            &consent,
            limits,
            || false,
            |p, n| r.metadata_only(p, n)
        ),
        Err(Error::Consent)
    ));
    assert!(matches!(
        refresh::apply(
            &r.refresh(),
            &consent,
            limits,
            || true,
            |_, _| panic!("network")
        ),
        Err(Error::Cancelled)
    ));
    for failure in [Error::Transport, Error::Unavailable] {
        let mut failure = Some(failure);
        let result = refresh::apply(
            &r.refresh(),
            &consent,
            limits,
            || false,
            |p, n| {
                if p.ends_with("targets.json") {
                    return Err(failure.take().expect("one attempt"));
                }
                r.metadata_only(p, n)
            },
        );
        assert!(result.is_err() && failure.is_none());
    }
    let mut pass = 0;
    let result = refresh::apply(
        &r.refresh(),
        &consent,
        limits,
        || false,
        |p, n| {
            if p == "metadata/1.root.json" {
                pass += 1;
                if pass == 2 {
                    r.chain(3, 3, 3).expect("replace signed offer");
                }
            }
            r.metadata_only(p, n)
        },
    );
    assert_eq!(pass, 2);
    assert!(matches!(result, Err(Error::Consent)));
    let mut expired = r.body("timestamp.json")?;
    expired["expires"] = json!(PAST);
    r.write("timestamp.json", &sign(&expired, &[&r.keys[1]]))?;
    assert!(matches!(r.review_refresh(), Err(Error::Expired)));
    expired["expires"] = json!(FUTURE);
    r.write("timestamp.json", &sign(&expired, &[&r.keys[2]]))?;
    assert!(matches!(r.review_refresh(), Err(Error::Signature)));
    assert_eq!(before, fs::read(path)?);
    Ok(())
}

#[test]
fn unchanged_selection_accepts_dual_quorum_rotation_and_new_expiry() -> Test {
    let mut r = Repo::language()?;
    r.install_online(V1)?;
    let old = std::mem::replace(&mut r.keys[0], key());
    let next = r.root_role(2);
    r.write("2.root.json", &sign(&next, &[&r.keys[0]]))?;
    assert!(r.review_refresh().is_err());
    r.write("2.root.json", &sign(&next, &[&old, &r.keys[0]]))?;
    r.chain(2, 2, 2)?;
    let consent = r.review_refresh()?.approval_digest()?;
    let receipt = serde_json::to_value(r.update_trust(&consent)?)?;
    assert_eq!(receipt["eligibility"], "eligible");
    let state = serde_json::to_value(status(
        &r.root,
        RUST_ID,
        ResolutionLimits::default(),
        || false,
    )?)?;
    assert_eq!(state["trusted_root"]["version"], 2);
    assert_eq!(state["eligibility"], "eligible");
    fs::remove_file(r.metadata("2.root.json"))?;
    assert!(matches!(r.review_refresh(), Err(Error::Rotation)));
    Ok(())
}

#[test]
fn same_version_different_hash_withdraws_the_original_and_never_replaces_it() -> Test {
    let mut r = Repo::language()?;
    r.install_online(V1)?;
    let base = r.root.join(RUST_ID);
    let payload = base.join("versions").join(V1).join("bundle.tbnd");
    let bytes = fs::read(&payload)?;
    r.targets[format!("{RUST_ID}-{V1}-portable.tbnd")]["hashes"]["sha256"] = json!("0".repeat(64));
    r.chain(2, 2, 2)?;
    let report = r.review_refresh()?;
    assert_eq!(serde_json::to_value(&report)?["eligibility"], "withdrawn");
    r.update_trust(&report.approval_digest()?)?;
    assert_eq!(fs::read(payload)?, bytes);
    assert_eq!(
        status(&r.root, RUST_ID, Default::default(), || false)?.eligibility,
        "withdrawn"
    );
    Ok(())
}

#[test]
fn expired_local_evidence_can_be_renewed_or_completed_after_interruption() -> Test {
    let r = Repo::language()?;
    r.install_online(V1)?;
    let base = r.root.join(RUST_ID);
    let path = base.join("trust.json");
    let mut state: Value = serde_json::from_slice(&fs::read(&path)?)?;
    let mut role = r.body("timestamp.json")?;
    role["expires"] = json!(PAST);
    role["version"] = json!(2);
    state["timestamp"] = serde_json::from_slice(&sign(&role, &[&r.keys[1]]))?;
    fs::write(
        &path,
        local::encode(&serde_json::from_value::<Trust>(state)?)?,
    )?;
    r.chain(3, 3, 3)?;
    let report = r.review_refresh()?;
    let view = serde_json::to_value(&report)?;
    assert_eq!(view["prior_eligibility"], "expired");
    assert_eq!(view["eligibility"], "eligible");
    let token = report.approval_digest()?;
    let partial = refresh::apply(
        &r.refresh(),
        &token,
        Default::default(),
        || {
            fs::read(&path)
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                .is_some_and(|t| t["complete"] == false)
        },
        |p, n| r.metadata_only(p, n),
    );
    assert!(matches!(partial, Err(Error::Cancelled)));
    let review = r.review_refresh()?;
    assert_eq!(
        serde_json::to_value(&review)?["prior_eligibility"],
        "incomplete"
    );
    assert!(matches!(r.update_trust(&token), Err(Error::Consent)));
    r.update_trust(&review.approval_digest()?)?;
    assert_eq!(
        status(&r.root, RUST_ID, Default::default(), || false)?.eligibility,
        "eligible"
    );
    Ok(())
}

#[test]
fn disabled_policy_persists_and_removed_selections_never_connect() -> Test {
    let r = Repo::language()?;
    r.install_online(V1)?;
    r.chain(2, 2, 2)?;
    let old = r.review_refresh()?.approval_digest()?;
    let choose = |exclusion| -> Result<()> {
        let request = policy::Request {
            root: &r.root,
            id: RUST_ID,
            exclusion,
        };
        let digest = policy::preview(&request, Default::default(), || false)?.approval_digest()?;
        policy::apply(&request, &digest, Default::default(), || false)
    };
    choose(Some(discovery::Exclusion::Disabled))?;
    assert!(matches!(r.update_trust(&old), Err(Error::Consent)));
    let path = r.root.join("discovery.json");
    let disabled = fs::read(&path)?;
    let next = r.review_refresh()?;
    assert_eq!(serde_json::to_value(&next)?["exclusion"], "disabled");
    r.update_trust(&next.approval_digest()?)?;
    assert_eq!(disabled, fs::read(&path)?);
    let no_contact = || {
        let mut calls = 0;
        let rejected = refresh::preview(
            &r.refresh(),
            Default::default(),
            || false,
            |_, _| {
                calls += 1;
                Err(Error::Transport)
            },
        );
        assert!(matches!(rejected, Err(Error::Ineligible)));
        assert_eq!(calls, 0);
    };
    choose(Some(discovery::Exclusion::Removed))?;
    no_contact();
    let token =
        uninstall::preview(&r.root, RUST_ID, Default::default(), || false)?.approval_digest()?;
    uninstall::apply(&r.root, RUST_ID, &token, Default::default(), || false)?;
    choose(None)?;
    no_contact();
    Ok(())
}
