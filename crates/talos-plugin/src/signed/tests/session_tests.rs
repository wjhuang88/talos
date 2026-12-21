//! Session approvals never authorize installation, and installation never authorizes dispatch.
use super::*;
use talos_text::SharedLanguageProvider;

#[path = "lock_holder.rs"]
mod lock_holder;

#[path = "choice_tests.rs"]
mod choice_tests;

fn versioned(version: &str) -> Test<Vec<u8>> {
    let payload = json!({"Result":[{"name":version,"file":"","kind":"fn","line":1}]}).to_string();
    let wat = format!(
        r#"(module
        (memory (export "memory") 1)
        (data (i32.const 0) {payload:?})
        (func (export "talos_language_abi_version") (result i32) i32.const 2)
        (func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)
        (func (export "talos_language_run") (param i32 i32) (result i64) i64.const {}))"#,
        payload.len()
    );
    Ok(wat::parse_str(wat)?)
}

fn installed() -> Test<Repo> {
    let mut r = Repo::language()?;
    for v in [V1, V2] {
        r.add_for(
            RUST_ID,
            v,
            "portable",
            &language_archive(v, versioned(v)?, |m| m)?,
        )?;
    }
    r.chain(1, 1, 1)?;
    r.install_online(V1)?;
    Ok(r)
}

fn review(r: &Repo) -> Result<String> {
    session::preview(&r.root, Language::Rust, ResolutionLimits::default(), || {
        false
    })?
    .approval_digest()
}

fn bind(r: &Repo, approval: &str) -> Result<session::Binding> {
    session::bind(
        &r.root,
        &[(Language::Rust, approval)],
        &[],
        Default::default(),
        ResolutionLimits::default(),
        || false,
    )?
    .pop()
    .ok_or(Error::State)
}

fn dispatch(context: &SharedLanguageProvider) -> Option<String> {
    context
        .with_symbols(|s| s.list_symbols("rust", "fn test(){}", "", None))?
        .ok()?
        .pop()
        .map(|s| s.name)
}

fn deferred(r: &Repo, approval: &str) -> Result<session::Binding> {
    session::bind_deferred(
        &r.root,
        &[(Language::Rust, approval)],
        &[],
        Default::default(),
        ResolutionLimits::default(),
        || false,
    )?
    .pop()
    .ok_or(Error::State)
}

#[test]
fn explicit_deferred_choices_pin_without_probing_and_never_resume_after_revocation() -> Test {
    let r = installed()?;
    assert!(matches!(deferred(&r, &"0".repeat(64)), Err(Error::Consent)));
    let approved = review(&r)?;
    let owner = deferred(&r, &approved)?;
    assert!(!owner.from_saved_choice());
    let handle = owner.context();
    let counts = owner.counters();
    owner.recheck(|| false)?;
    assert!(!owner.is_initialized());
    assert_eq!(counts(), [0; 4]);
    r.install_online(V2)?;
    assert!(matches!(deferred(&r, &approved), Err(Error::Consent)));
    for _ in 0..2 {
        assert_eq!(dispatch(&handle).as_deref(), Some(V1));
    }
    assert_eq!(counts(), [1, 1, 2, 0]);
    assert!(owner.is_initialized());
    change_exclusion(&r, RUST_ID, Some(discovery::Exclusion::Disabled))?;
    change_exclusion(&r, RUST_ID, None)?;
    assert!(dispatch(&handle).is_none());
    assert!(!owner.is_active());
    drop(owner);
    assert_eq!(counts(), [1, 1, 2, 0]);
    drop(handle);
    assert_eq!(counts(), [1, 1, 2, 1]);
    Ok(())
}

#[test]
fn approval_is_for_one_eligible_selection_and_pins_the_admitted_bytes() -> Test {
    let r = installed()?;
    let first = review(&r)?;
    assert_eq!(first, review(&r)?);
    assert!(matches!(
        bind(&r, &r.offer(V1)?.approval_digest()?),
        Err(Error::Consent)
    ));
    let old = bind(&r, &first)?;
    let retained = old.context();
    assert_eq!(dispatch(&retained).as_deref(), Some(V1));
    r.install_online(V2)?;
    assert!(matches!(bind(&r, &first), Err(Error::Consent)));
    let new = bind(&r, &review(&r)?)?;
    assert_eq!(dispatch(&new.context()).as_deref(), Some(V2));
    assert_eq!(dispatch(&retained).as_deref(), Some(V1));
    let req = Request {
        id: RUST_ID,
        ..r.request(Action::Rollback)
    };
    let limits = ResolutionLimits::default();
    apply(
        &req,
        &preview(&req, limits, || false)?.approval_digest()?,
        limits,
        || false,
    )?;
    let restored = bind(&r, &review(&r)?)?;
    assert_eq!(dispatch(&restored.context()).as_deref(), Some(V1));
    assert_eq!(dispatch(&new.context()).as_deref(), Some(V2));
    drop(old);
    assert!(dispatch(&retained).is_none());
    assert_eq!(dispatch(&restored.context()).as_deref(), Some(V1));
    Ok(())
}

#[test]
fn exclusion_checked_inside_each_symbol_call_cannot_be_undone_for_a_retained_handle() -> Test {
    let r = installed()?;
    let token = review(&r)?;
    let owner = bind(&r, &token)?;
    let handle = owner.context();
    let path = r.root.join("discovery.json");
    let mut denied = false;
    handle.with_symbols(|s| {
        assert!(s.list_symbols("rust", "", "", None).is_ok());
        fs::write(
            &path,
            br#"{"schema_version":1,"exclusions":{"talos-language-rust":"disabled"}}"#,
        )
        .expect("disable");
        denied = s.list_symbols("rust", "", "", None).is_err();
    });
    assert!(denied);
    assert!(review(&r).is_err());
    assert!(bind(&r, &token).is_err());
    fs::remove_file(path)?;
    assert!(dispatch(&handle).is_none());
    assert!(!owner.is_active());
    assert_eq!(
        dispatch(&bind(&r, &review(&r)?)?.context()).as_deref(),
        Some(V1)
    );
    Ok(())
}

#[test]
fn only_complete_conflict_free_current_choices_can_start() -> Test {
    use discovery::Source;
    let r = installed()?;
    let approval = review(&r)?;
    let choices = [(Language::Rust, approval.as_str())];
    let limits = ResolutionLimits::default();
    for sources in [
        vec![Source::BuiltIn(RUST_ID.into())],
        vec![Source::Explicit {
            directory: r.source.clone(),
            component: RUST_ID.into(),
            version: V2.into(),
            loaded: true,
        }],
        vec![Source::BuiltIn("other".into()); 65],
    ] {
        assert!(
            session::bind(
                &r.root,
                &choices,
                &sources,
                Default::default(),
                limits,
                || false
            )
            .is_err()
        );
    }
    assert!(
        session::bind(
            &r.root,
            &[choices[0]; 2],
            &[],
            Default::default(),
            limits,
            || false
        )
        .is_err()
    );
    assert!(matches!(
        session::bind(&r.root, &choices, &[], Default::default(), limits, || true),
        Err(Error::Cancelled)
    ));
    assert!(matches!(
        session::preview(
            &r.root,
            Language::Rust,
            ResolutionLimits {
                timeout: std::time::Duration::ZERO
            },
            || false
        ),
        Err(Error::Cancelled)
    ));
    assert!(session::preview(Path::new("relative"), Language::Rust, limits, || false).is_err());
    let other = r.root.with_file_name("other");
    fs::rename(&r.root, &other)?;
    assert!(matches!(
        session::bind(&other, &choices, &[], Default::default(), limits, || false),
        Err(Error::Consent)
    ));
    fs::rename(other, &r.root)?;
    let unexpected = r.root.join("unknown");
    local::mkdir(&unexpected)?;
    assert!(review(&r).is_err());
    assert!(bind(&r, &approval).is_err());
    fs::remove_dir(unexpected)?;
    let owner = bind(&r, &approval)?;
    let held = local::lock(&r.root, RUST_ID)?;
    assert!(review(&r).is_err());
    assert!(bind(&r, &approval).is_err());
    assert!(matches!(owner.recheck(|| false), Err(Error::Busy)));
    assert!(dispatch(&owner.context()).is_none());
    drop(held);
    assert_eq!(dispatch(&owner.context()).as_deref(), Some(V1));
    fs::write(
        r.root.join(RUST_ID).join("selection.pending"),
        b"incomplete",
    )?;
    assert!(review(&r).is_err());
    assert!(dispatch(&owner.context()).is_none());
    assert!(!owner.is_active());
    Ok(())
}

#[test]
fn stale_source_and_receipt_changes_require_separate_session_consent() -> Test {
    let r = installed()?;
    let initial = review(&r)?;
    let req = Request {
        id: RUST_ID,
        ..r.request(Action::Install(V1))
    };
    let limits = ResolutionLimits::default();
    apply(
        &req,
        &preview(&req, limits, || false)?.approval_digest()?,
        limits,
        || false,
    )?;
    assert!(matches!(bind(&r, &initial), Err(Error::Consent)));
    let local = review(&r)?;
    let owner = bind(&r, &local)?;
    let dir = r.root.join(RUST_ID).join("versions").join(V1);
    let receipt = dir.join("receipt.json");
    let raw = fs::read(&receipt)?;
    let mut data: Value = serde_json::from_slice(&raw)?;
    data["https_source"] = json!("https://other.example.org/rust/");
    let changed: store::Receipt = serde_json::from_value(data)?;
    // A shared receipt lease can deny in-place writes on Windows. Replace
    // the path to model an out-of-band edit on every platform.
    let replacement = dir.join("replacement");
    fs::write(&replacement, local::encode(&changed)?)?;
    fs::rename(&replacement, &receipt)?;
    assert!(matches!(bind(&r, &local), Err(Error::Consent)));
    assert!(owner.recheck(|| false).is_err());
    fs::write(&receipt, raw)?;
    assert!(dispatch(&owner.context()).is_none());
    let fresh = bind(&r, &local)?;
    let path = dir.join("bundle.tbnd");
    let mut bytes = fs::read(&path)?;
    bytes[12] ^= 1;
    fs::write(&path, bytes)?;
    assert!(review(&r).is_err());
    assert!(bind(&r, &local).is_err());
    assert!(dispatch(&fresh.context()).is_none());
    assert!(!fresh.is_active());
    Ok(())
}

#[test]
fn verified_updates_advance_the_floor_and_withdraw_a_retained_release() -> Test {
    let mut r = installed()?;
    let owner = bind(&r, &review(&r)?)?;
    let handle = owner.context();
    let replay = bind(&r, &review(&r)?)?;
    let path = r.root.join(RUST_ID).join("trust.json");
    let first = fs::read(&path)?;
    r.chain(2, 2, 2)?;
    r.install_online(V2)?;
    let second = fs::read(&path)?;
    assert_eq!(dispatch(&handle).as_deref(), Some(V1));
    replay.recheck(|| false)?;
    fs::write(&path, first)?;
    assert!(matches!(replay.recheck(|| false), Err(Error::Replay)));
    fs::write(&path, &second)?;
    assert!(!replay.is_active());
    let newer = bind(&r, &review(&r)?)?;
    r.targets
        .as_object_mut()
        .expect("targets")
        .remove(&format!("{RUST_ID}-{V1}-portable.tbnd"));
    r.chain(3, 3, 3)?;
    r.install_online(V2)?;
    assert!(dispatch(&handle).is_none());
    assert!(!owner.is_active());
    assert_eq!(dispatch(&newer.context()).as_deref(), Some(V2));
    Ok(())
}

#[test]
fn recheck_after_wait_retires_queued_work_and_discards_late_output() -> Test {
    let r = installed()?;
    let owner = bind(&r, &review(&r)?)?;
    let first = owner.context();
    let queued = first.clone();
    let (ready, wait) = std::sync::mpsc::channel();
    let (resume, resumed) = std::sync::mpsc::channel();
    let running = std::thread::spawn(move || {
        first.with_symbols(|s| {
            let output = s.list_symbols("rust", "", "", None);
            ready.send(()).expect("ready");
            resumed.recv().expect("resume");
            output
        })
    });
    wait.recv()?;
    let (called, callback) = std::sync::mpsc::channel();
    let queued = std::thread::spawn(move || queued.with_symbols(|_| called.send(())));
    owner.stop();
    drop(owner);
    let limits = ResolutionLimits::default();
    let token = uninstall::preview(&r.root, RUST_ID, limits, || false)?.approval_digest()?;
    let busy = uninstall::apply(&r.root, RUST_ID, &token, limits, || false);
    resume.send(())?;
    assert!(matches!(busy, Err(Error::Busy)));
    assert!(running.join().expect("running").is_none());
    assert!(queued.join().expect("queued").is_none());
    assert!(callback.try_recv().is_err());
    uninstall::apply(&r.root, RUST_ID, &token, limits, || false)?;
    Ok(())
}

#[test]
fn invalid_policy_or_initial_authority_retires_the_binding() -> Test {
    let r = installed()?;
    let approval = review(&r)?;
    let policy = r.root.join("discovery.json");
    let path = r.root.join(RUST_ID).join("trust.json");
    for (file, bytes) in [
        (
            &policy,
            br#"{"schema_version":1,"exclusions":{"talos-language-rust":"removed"}}"#.as_slice(),
        ),
        (&policy, b"not-json"),
        (&path, b"{}"),
    ] {
        let active = bind(&r, &approval)?;
        let prior = fs::read(file).ok();
        fs::write(file, bytes)?;
        assert!(review(&r).is_err());
        assert!(active.recheck(|| false).is_err());
        if let Some(bytes) = prior {
            fs::write(file, bytes)?;
        } else {
            fs::remove_file(file)?;
        }
        assert!(!active.is_active());
        assert!(dispatch(&active.context()).is_none());
    }
    let before = bind(&r, &approval)?;
    let other = installed()?;
    let foreign = other.root.join(RUST_ID).join("trust.json");
    fs::copy(foreign, path)?;
    assert!(before.recheck(|| false).is_err());
    assert!(!before.is_active());
    assert!(bind(&r, &approval).is_err());
    Ok(())
}

#[test]
fn verify_adjacent_rotation_but_never_skip_an_unobserved_root() -> Test {
    let mut r = installed()?;
    let first = review(&r)?;
    let observed = bind(&r, &first)?;
    let missed = bind(&r, &first)?;
    for i in 2..=3 {
        let old = std::mem::replace(&mut r.keys[0], key());
        r.write(
            &format!("{i}.root.json"),
            &sign(&r.root_role(i), &[&old, &r.keys[0]]),
        )?;
        r.chain(i, i, i)?;
        r.install_online(V1)?;
        assert_eq!(dispatch(&observed.context()).as_deref(), Some(V1));
    }
    assert!(matches!(
        missed.recheck(|| false),
        Err(Error::Rotation | Error::Signature)
    ));
    assert!(!missed.is_active());
    assert!(matches!(bind(&r, &first), Err(Error::Consent)));
    Ok(())
}

#[test]
fn only_a_reviewed_batch_can_probe_the_actual_abi() -> Test {
    for code in ["i32.const 1", "unreachable", "(loop br 0) unreachable"] {
        let mut r = Repo::language()?;
        let module = wat::parse_str(format!(
            r#"(module
            (memory (export "memory") 1)
            (func (export "talos_language_abi_version") (result i32) {code})
            (func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)
            (func (export "talos_language_run") (param i32 i32) (result i64) unreachable))"#
        ))?;
        r.add_for(
            RUST_ID,
            V1,
            "portable",
            &language_archive(V1, module, |m| m)?,
        )?;
        r.chain(1, 1, 1)?;
        r.install_online(V1)?;
        let approval = review(&r)?;
        assert!(matches!(bind(&r, &"a".repeat(64)), Err(Error::Consent)));
        assert!(matches!(bind(&r, &approval), Err(Error::Guest)));
        let lazy = deferred(&r, &approval)?;
        let counts = lazy.counters();
        assert_eq!(counts(), [0; 4]);
        for _ in 0..2 {
            assert!(dispatch(&lazy.context()).is_none());
        }
        assert!(!lazy.is_active());
        assert!(!lazy.is_initialized());
        assert_eq!(counts(), [1, 1, 0, 0]);
    }
    Ok(())
}

#[test]
fn static_profile_is_required_for_local_origins_and_forbids_imports() -> Test {
    let mut r = Repo::language()?;
    let limits = ResolutionLimits::default();
    let wasm = wat::parse_str(
        r#"(module
        (import "host" "hidden" (func))
        (memory (export "memory") 1)
        (func (export "talos_language_abi_version") (result i32) i32.const 2)
        (func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)
        (func (export "talos_language_run") (param i32 i32) (result i64) unreachable))"#,
    )?;
    assert!(crate::archive::PortableArchive::read(&language_archive(V1, wasm, |m| m)?).is_err());
    let missing_notices = portable(V1, |m| {
        m.replace("assets/third-party-notices.txt", "assets/other.txt")
    })?;
    r.add_for(RUST_ID, V1, "portable", &missing_notices)?;
    r.chain(1, 1, 1)?;
    let req = Request {
        id: RUST_ID,
        ..r.request(Action::Install(V1))
    };
    apply(
        &req,
        &preview(&req, limits, || false)?.approval_digest()?,
        limits,
        || false,
    )?;
    assert!(review(&r).is_err());
    Ok(())
}

#[test]
fn expired_local_chain_retires_an_already_serving_binding() -> Test {
    let r = installed()?;
    let token = review(&r)?;
    let owner = bind(&r, &token)?;
    let path = r.root.join(RUST_ID).join("trust.json");
    let mut state: Value = serde_json::from_slice(&fs::read(&path)?)?;
    let mut timestamp = r.body("timestamp.json")?;
    timestamp["expires"] = json!(PAST);
    timestamp["version"] = json!(2);
    state["timestamp"] = serde_json::from_slice(&sign(&timestamp, &[&r.keys[1]]))?;
    let expired: Trust = serde_json::from_value(state)?;
    fs::write(path, local::encode(&expired)?)?;
    assert!(matches!(owner.recheck(|| false), Err(Error::Expired)));
    assert!(!owner.is_active());
    assert!(dispatch(&owner.context()).is_none());
    assert!(review(&r).is_err());
    assert!(bind(&r, &token).is_err());
    Ok(())
}

#[test]
fn language_choices_do_not_share_consent_source_or_revocation() -> Test {
    let r = installed()?;
    // A verified helper in the same store participates in inventory but can
    // neither become a language candidate nor prevent distinct language use.
    if let Some(host) = target::host() {
        let mut helper = native_tests::repository(host)?;
        helper.root.clone_from(&r.root);
        native_tests::apply_native(&helper, Action::Install(V1))?;
    }
    install_python(&r)?;
    let python = Language::Python;
    let limits = ResolutionLimits::default();
    let rust_token = review(&r)?;
    let py_token = session::preview(&r.root, python, limits, || false)?.approval_digest()?;
    let batch = |a, b| {
        session::bind(
            &r.root,
            &[(Language::Rust, a), (python, b)],
            &[],
            Default::default(),
            limits,
            || false,
        )
    };
    assert!(matches!(batch(&py_token, &rust_token), Err(Error::Consent)));
    let owners = batch(&rust_token, &py_token)?;
    let py = owners
        .iter()
        .find(|b| b.language() == python)
        .ok_or("python")?
        .context();
    let rust = owners
        .iter()
        .find(|b| b.language() == Language::Rust)
        .ok_or("rust")?
        .context();
    assert!(dispatch(&py).is_none());
    let python_call = || py.with_symbols(|p| p.list_symbols("python", "", "", None));
    assert_eq!(python_call().ok_or("python")??[0].name, "python");
    assert_eq!(dispatch(&rust).as_deref(), Some(V1));
    fs::write(
        r.root.join(policy::NAME),
        br#"{"schema_version":1,"exclusions":{"talos-language-rust":"removed"}}"#,
    )?;
    assert!(dispatch(&rust).is_none());
    assert_eq!(python_call().ok_or("python")??[0].name, "python");
    assert!(batch(&rust_token, &py_token).is_err());
    change_exclusion(&r, RUST_ID, None)?;
    let fresh = review(&r)?;
    assert_ne!(fresh, rust_token);
    assert_eq!(
        session::preview(&r.root, python, limits, || false)?.approval_digest()?,
        py_token
    );
    assert!(matches!(batch(&rust_token, &py_token), Err(Error::Consent)));
    let replaced = batch(&fresh, &py_token)?;
    assert_eq!(replaced.len(), 2);
    assert!(dispatch(&rust).is_none());
    assert_eq!(python_call().ok_or("python")??[0].name, "python");
    drop(owners);
    assert!(python_call().is_none());
    Ok(())
}

#[test]
fn admission_rechecks_the_policy_bytes_that_established_eligibility() -> Test {
    use discovery::inventory;
    let r = installed()?;
    let path = r.root.join(policy::NAME);
    let excluded = br#"{"schema_version":1,"exclusions":{"talos-language-rust":"disabled"}}"#;
    let clear = br#"{"schema_version":1,"exclusions":{}}"#;
    fs::write(&path, excluded)?;
    assert!(review(&r).is_err());
    fs::write(&path, clear)?;
    guarded(
        ResolutionLimits::default(),
        || false,
        |guard| {
            let mut report = discovery::Report {
                managed_only: true,
                issues: Default::default(),
                rows: vec![],
            };
            let (views, policy) =
                inventory::collect(&r.root, &[], guard, &mut report, |_, _, _, _| Ok(()))?;
            report.finish();
            assert!(
                report
                    .rows
                    .iter()
                    .any(|row| row.bundle_id.as_deref() == Some(RUST_ID)
                        && row.eligible == Some(true))
            );
            assert_eq!(policy.as_deref(), Some(clear.as_slice()));
            inventory::recheck(&r.root, &views, policy.as_deref(), guard)?;
            // The operator restores the original exclusion before the ABI probe.
            fs::write(&path, excluded)?;
            assert!(inventory::recheck(&r.root, &views, policy.as_deref(), guard).is_err());
            Ok(())
        },
    )?;
    Ok(())
}

fn change_exclusion(r: &Repo, id: &str, exclusion: Option<discovery::Exclusion>) -> Result<()> {
    let req = policy::Request {
        root: &r.root,
        id,
        exclusion,
    };
    let limits = ResolutionLimits::default();
    let token = policy::preview(&req, limits, || false)?.approval_digest()?;
    policy::apply(&req, &token, limits, || false)
}

#[test]
fn revocation_survives_clear_before_or_after_observation() -> Test {
    use discovery::Exclusion::{Disabled, Removed};
    for choice in [Disabled, Removed] {
        for observed in [false, true] {
            let r = installed()?;
            let first = review(&r)?;
            let owner = bind(&r, &first)?;
            let handle = owner.context();
            let clone = handle.clone();
            assert_eq!(dispatch(&handle).as_deref(), Some(V1));
            change_exclusion(&r, RUST_ID, Some(choice))?;
            if observed {
                assert!(owner.recheck(|| false).is_err());
            }
            change_exclusion(&r, RUST_ID, None)?;
            assert!(dispatch(&clone).is_none());
            assert!(!owner.is_active());
            assert!(dispatch(&handle).is_none());
            assert!(matches!(bind(&r, &first), Err(Error::Consent)));
            let next = review(&r)?;
            assert_ne!(first, next);
            let new = bind(&r, &next)?;
            assert_eq!(dispatch(&new.context()).as_deref(), Some(V1));
            assert!(dispatch(&clone).is_none());
        }
    }
    Ok(())
}

#[test]
fn revocation_invalidates_approval_even_when_no_binding_was_live() -> Test {
    let r = installed()?;
    let token = review(&r)?;
    change_exclusion(&r, RUST_ID, Some(discovery::Exclusion::Disabled))?;
    change_exclusion(&r, RUST_ID, None)?;
    assert!(matches!(bind(&r, &token), Err(Error::Consent)));
    let active = bind(&r, &review(&r)?)?;
    // A missing policy means revision zero, including on the first check.
    fs::remove_file(r.root.join(policy::NAME))?;
    assert!(active.recheck(|| false).is_err());
    assert!(!active.is_active());
    Ok(())
}

#[test]
fn revocation_while_queued_is_checked_after_acquiring_the_provider() -> Test {
    let r = installed()?;
    let owner = bind(&r, &review(&r)?)?;
    let first = owner.context();
    let queued = first.clone();
    let (ready, wait) = std::sync::mpsc::channel();
    let (resume, resumed) = std::sync::mpsc::channel();
    let running = std::thread::spawn(move || {
        first.with_symbols(|s| {
            let result = s.list_symbols("rust", "", "", None);
            ready.send(()).expect("ready");
            resumed.recv().expect("resume");
            result
        })
    });
    wait.recv()?;
    let (entered, waiting) = std::sync::mpsc::channel();
    let later = std::thread::spawn(move || {
        entered.send(()).expect("waiting");
        dispatch(&queued)
    });
    waiting.recv()?;
    change_exclusion(&r, RUST_ID, Some(discovery::Exclusion::Removed))?;
    change_exclusion(&r, RUST_ID, None)?;
    resume.send(())?;
    assert_eq!(
        running.join().expect("first").ok_or("first call")??[0].name,
        V1
    );
    assert!(later.join().expect("queued").is_none());
    assert!(!owner.is_active());
    Ok(())
}

#[test]
fn revocation_after_uninstall_blocks_same_version_reuse() -> Test {
    let r = installed()?;
    let first = review(&r)?;
    let limits = ResolutionLimits::default();
    let preview = uninstall::preview(&r.root, RUST_ID, limits, || false)?;
    let rendered = serde_json::to_value(&preview)?;
    assert!(rendered["policy"]["revision"]["migration_warning"].is_string());
    assert!(!r.root.join(policy::NAME).exists());
    uninstall::apply(
        &r.root,
        RUST_ID,
        &preview.approval_digest()?,
        limits,
        || false,
    )?;
    let path = r.root.join(policy::NAME);
    let state = fs::read(&path)?;
    r.install_online(V1)?;
    assert_eq!(fs::read(&path)?, state);
    assert!(review(&r).is_err());
    change_exclusion(&r, RUST_ID, None)?;
    let renewed = review(&r)?;
    assert_ne!(renewed, first);
    assert!(matches!(bind(&r, &first), Err(Error::Consent)));
    let owner = bind(&r, &renewed)?;
    assert_eq!(dispatch(&owner.context()).as_deref(), Some(V1));
    change_exclusion(&r, "another", Some(discovery::Exclusion::Removed))?;
    assert_eq!(review(&r)?, renewed);
    assert_eq!(dispatch(&owner.context()).as_deref(), Some(V1));
    Ok(())
}

fn install_python(r: &Repo) -> Test {
    let mut other = Repo::new()?;
    let python = Language::Python;
    other.targets = json!({});
    other.add_for(
        python.id(),
        V1,
        "portable",
        &language_archive(V1, versioned("python")?, |m| m.replace("rust", "python"))?,
    )?;
    other.chain(1, 1, 1)?;
    let req = Request {
        id: python.id(),
        root: &r.root,
        ..other.request(Action::Install(V1))
    };
    let limits = ResolutionLimits::default();
    apply(
        &req,
        &preview(&req, limits, || false)?.approval_digest()?,
        limits,
        || false,
    )?;
    Ok(())
}
