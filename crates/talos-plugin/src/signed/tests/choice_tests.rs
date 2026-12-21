use super::*;
use session::choice::{self, Operation::*};

fn token(r: &Repo, op: choice::Operation) -> Result<String> {
    choice::preview(&r.root, Language::Rust, op, Default::default(), || false)?.approval_digest()
}

fn confirm(r: &Repo, op: choice::Operation, expected: &str) -> Result<()> {
    choice::apply(
        &r.root,
        Language::Rust,
        op,
        expected,
        Default::default(),
        || false,
    )
}

fn change(r: &Repo, op: choice::Operation) -> Result<()> {
    confirm(r, op, &token(r, op)?)
}

fn selection(r: &Repo) -> PathBuf {
    r.root.join(RUST_ID).join("selection.json")
}

fn saved(r: &Repo) -> Test<Value> {
    Ok(serde_json::from_slice(&fs::read(selection(r))?)?)
}

#[test]
fn first_unused_consent_cannot_survive_a_round_trip() -> Test {
    let r = installed()?;
    let legacy = saved(&r)?;
    assert!(matches!(token(&r, Remember), Err(Error::PrepareChoice)));
    let pre = token(&r, Prepare)?;
    assert_eq!(saved(&r)?, legacy);
    confirm(&r, Prepare, &pre)?;
    assert!(token(&r, Prepare).is_err());
    assert!(confirm(&r, Remember, &pre).is_err());
    let empty = saved(&r)?;
    assert_eq!(empty["schema_version"], 6);
    assert_eq!(empty["generation"], 1);
    assert_eq!(empty["current"], legacy["current"]);
    assert!(empty.get("saved_choice").is_none());
    let first = token(&r, Remember)?;
    let session = review(&r)?;
    assert!(confirm(&r, Remember, &session).is_err());
    assert!(confirm(&r, Forget, &first).is_err());
    assert!(bind(&r, &first).is_err());
    r.install_online(V2)?;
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
    assert_eq!(saved(&r)?["generation"], 3);
    assert!(confirm(&r, Remember, &first).is_err());
    assert!(saved(&r)?.get("saved_choice").is_none());
    change(&r, Remember)?;
    let chosen = saved(&r)?;
    assert_eq!(chosen["generation"], 4);
    assert!(chosen["saved_choice"].is_string());
    change(&r, Remember)?;
    assert_eq!(chosen, saved(&r)?);
    let old = token(&r, Forget)?;
    change(&r, Forget)?;
    assert!(confirm(&r, Forget, &old).is_err());
    change(&r, Forget)?;
    assert_eq!(saved(&r)?["generation"], 5);
    assert!(saved(&r)?.get("saved_choice").is_none());
    Ok(())
}

#[test]
fn explicit_forget_survives_a_missing_guest_and_preserves_install_history() -> Test {
    let r = installed()?;
    r.install_online(V2)?;
    change(&r, Prepare)?;
    change(&r, Remember)?;
    let before = saved(&r)?;
    r.install_online(V2)?;
    assert_eq!(saved(&r)?, before);
    let path = r
        .root
        .join(RUST_ID)
        .join("versions")
        .join(V2)
        .join("bundle.tbnd");
    fs::remove_file(path)?;
    assert!(token(&r, Remember).is_err());
    change(&r, Forget)?;
    let after = saved(&r)?;
    assert!(after.get("saved_choice").is_none());
    assert_eq!(after["current"], before["current"]);
    assert_eq!(after["previous"], before["previous"]);
    Ok(())
}

#[test]
fn busy_and_cancelled_writers_preserve_the_entire_selection() -> Test {
    let r = installed()?;
    let preview = token(&r, Prepare)?;
    let before = fs::read(selection(&r))?;
    let base = r.root.join(RUST_ID);
    let lock = local::shared_lock(&base.join("install.lock"))?;
    assert!(confirm(&r, Prepare, &preview).is_err());
    drop(lock);
    let interrupted = base.join("selection.pending");
    fs::write(&interrupted, b"retain")?;
    assert!(confirm(&r, Prepare, &preview).is_err());
    assert_eq!(fs::read(&interrupted)?, b"retain");
    fs::remove_file(&interrupted)?;
    assert!(
        choice::apply(
            &r.root,
            Language::Rust,
            Prepare,
            &preview,
            Default::default(),
            || interrupted.exists()
        )
        .is_err()
    );
    assert_eq!(fs::read(selection(&r))?, before);
    assert!(!interrupted.exists() && !r.root.join(policy::PENDING).exists());
    confirm(&r, Prepare, &preview)?;
    Ok(())
}

fn startup(r: &Repo) -> Result<session::SavedLanguages> {
    session::bind_saved(&r.root, &[], Default::default(), Default::default(), || {
        false
    })
}

fn selected(r: &Repo) -> Result<session::Binding> {
    startup(r)?.bindings.pop().ok_or(Error::Session)
}

#[test]
fn startup_is_inert_until_the_first_matching_call_and_drops_after_the_last_handle() -> Test {
    use talos_text::{HighlightProvider, LanguageId};
    let r = installed()?;
    assert!(startup(&r)?.bindings.is_empty());
    change(&r, Prepare)?;
    assert!(startup(&r)?.bindings.is_empty());
    change(&r, Remember)?;
    let prior = saved(&r)?;
    let owner = selected(&r)?;
    let counts = owner.counters();
    let handle = owner.context();
    owner.recheck(|| false)?;
    assert!(owner.from_saved_choice() && !owner.is_initialized());
    assert!(handle.supports(&LanguageId::parse("rust").ok_or("rust")?));
    assert!(!handle.supports(&LanguageId::parse("python").ok_or("python")?));
    assert!(
        handle
            .with_symbols(|s| s.list_symbols("python", "", "", None))
            .ok_or("wrong language")?
            .is_err()
    );
    assert_eq!(counts(), [0, 0, 0, 0]);
    let other = handle.clone();
    let first = std::thread::spawn(move || dispatch(&other));
    assert_eq!(dispatch(&handle).as_deref(), Some(V1));
    assert_eq!(first.join().expect("first").as_deref(), Some(V1));
    assert!(owner.is_initialized());
    assert_eq!(counts(), [1, 1, 2, 0]);
    assert_eq!(saved(&r)?, prior);
    change(&r, Forget)?;
    assert!(startup(&r)?.bindings.is_empty());
    r.install_online(V2)?;
    assert_eq!(dispatch(&handle).as_deref(), Some(V1));
    drop(owner);
    assert!(dispatch(&handle).is_none());
    assert_eq!(counts(), [1, 1, 3, 0]);
    drop(handle);
    assert_eq!(counts(), [1, 1, 3, 1]);
    Ok(())
}

#[test]
fn saved_use_never_follows_revocation_or_an_uninstall_cycle() -> Test {
    let r = installed()?;
    change(&r, Prepare)?;
    let first = token(&r, Remember)?;
    confirm(&r, Remember, &first)?;
    let binding = selected(&r)?;
    let counts = binding.counters();
    let handle = binding.context();
    change_exclusion(&r, RUST_ID, Some(discovery::Exclusion::Disabled))?;
    assert!(startup(&r)?.bindings.is_empty());
    change_exclusion(&r, RUST_ID, None)?;
    assert_eq!(startup(&r)?.unavailable, [Language::Rust]);
    assert!(dispatch(&handle).is_none());
    assert!(!binding.is_active());
    assert_eq!(counts(), [0, 0, 0, 0]);
    drop(binding);
    change(&r, Remember)?;
    assert_eq!(selected(&r)?.version(), V1);
    let limits = ResolutionLimits::default();
    let removal = uninstall::preview(&r.root, RUST_ID, limits, || false)?.approval_digest()?;
    let remove = || uninstall::apply(&r.root, RUST_ID, &removal, limits, || false);
    assert!(matches!(remove(), Err(Error::Busy)));
    drop(handle);
    remove()?;
    r.install_online(V1)?;
    change_exclusion(&r, RUST_ID, None)?;
    assert!(matches!(token(&r, Remember), Err(Error::PrepareChoice)));
    change(&r, Prepare)?;
    assert_eq!(saved(&r)?["generation"], 1);
    assert!(confirm(&r, Remember, &first).is_err());
    assert!(startup(&r)?.bindings.is_empty());
    Ok(())
}

#[test]
fn invalid_saved_records_never_grant_admission() -> Test {
    let r = installed()?;
    change(&r, Prepare)?;
    change(&r, Remember)?;
    let file = selection(&r);
    let valid = fs::read_to_string(&file)?;
    for replacement in [
        valid.replace("\"generation\":2", "\"generation\":0"),
        valid.replace("\"generation\":2", "\"generation\":2,\"generation\":2"),
        valid.replace("\"schema_version\":6", "\"schema_version\":3"),
        valid.replace("\"generation\":2", "\"generation\":2,\"other\":true"),
        valid.replace("\"generation\":2", "\"generation\":18446744073709551616"),
    ] {
        assert_ne!(valid, replacement);
        fs::write(&file, replacement)?;
        assert!(startup(&r).is_err());
        assert!(token(&r, Remember).is_err());
    }
    fs::write(
        &file,
        valid.replace("\"generation\":2", "\"generation\":18446744073709551615"),
    )?;
    assert!(startup(&r)?.bindings.is_empty());
    assert!(token(&r, Forget).is_err());
    fs::write(&file, &valid)?;
    let conflict = [discovery::Source::BuiltIn(RUST_ID.into())];
    let result = session::bind_saved(
        &r.root,
        &conflict,
        Default::default(),
        Default::default(),
        || false,
    )?;
    assert!(result.bindings.is_empty());
    assert_eq!(result.unavailable, [Language::Rust]);
    assert!(matches!(
        session::bind_saved(&r.root, &[], Default::default(), Default::default(), || {
            true
        }),
        Err(Error::Cancelled)
    ));
    fs::write(r.root.join("partial"), b"")?;
    assert!(startup(&r).is_err());
    assert_eq!(fs::read_to_string(file)?, valid);
    Ok(())
}

#[test]
fn failed_first_probe_retires_without_receiving_source() -> Test {
    let mut r = Repo::language()?;
    let wasm = wat::parse_str(
        r#"(module
        (memory (export "memory") 1)
        (func (export "talos_language_abi_version") (result i32) unreachable)
        (func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)
        (func (export "talos_language_run") (param i32 i32) (result i64) unreachable))"#,
    )?;
    r.add_for(RUST_ID, V1, "portable", &language_archive(V1, wasm, |m| m)?)?;
    r.chain(1, 1, 1)?;
    r.install_online(V1)?;
    change(&r, Prepare)?;
    change(&r, Remember)?;
    let owner = selected(&r)?;
    let counts = owner.counters();
    assert_eq!(counts(), [0, 0, 0, 0]);
    assert!(dispatch(&owner.context()).is_none());
    assert!(!owner.is_active() && !owner.is_initialized());
    assert!(dispatch(&owner.context()).is_none());
    assert_eq!(counts(), [1, 1, 0, 0]);
    Ok(())
}

#[test]
fn switching_mirror_only_changes_the_choice_when_it_changes_the_selection() -> Test {
    use download::mirror;
    const FALLBACK: &str = "https://regional.example.org/rust/";
    let r = installed()?;
    change(&r, Prepare)?;
    change(&r, Remember)?;
    let prior = saved(&r)?;
    let deliver = |version| {
        let req = r.online(version);
        let limits = ResolutionLimits::default();
        let (review, _) =
            mirror::preview(&req, FALLBACK, limits, || false, |_, p, n| r.fetch(p, n))?;
        mirror::apply(
            &req,
            FALLBACK,
            &review.approval_digest()?,
            limits,
            || false,
            |site, p, n| {
                if site == BASE {
                    return Err(Error::Unavailable);
                }
                r.fetch(p, n)
            },
        )
    };
    assert_eq!(deliver(V1)?.target_source, None);
    assert_eq!(prior, saved(&r)?);
    assert_eq!(selected(&r)?.version(), V1);
    assert_eq!(deliver(V2)?.target_source, Some(FALLBACK));
    let next = saved(&r)?;
    assert_eq!(next["generation"], 3);
    assert_eq!(next["current"]["https_source"], FALLBACK);
    assert!(next.get("saved_choice").is_none());
    assert!(startup(&r)?.bindings.is_empty());
    Ok(())
}

#[test]
fn failed_download_can_change_trust_without_changing_the_saved_record() -> Test {
    let r = installed()?;
    change(&r, Prepare)?;
    change(&r, Remember)?;
    let pinned = selected(&r)?;
    let original = saved(&r)?;
    let reviewed = token(&r, Remember)?;
    r.chain(2, 2, 2)?;
    let approval = r.offer(V2)?.approval_digest()?;
    let result = download::apply(
        &r.online(V2),
        &approval,
        Default::default(),
        || false,
        |file, n| {
            if file.starts_with("targets/") {
                return Err(Error::Unavailable);
            }
            r.fetch(file, n)
        },
    );
    assert!(result.is_err());
    assert_eq!(saved(&r)?, original);
    assert_eq!(startup(&r)?.unavailable, [Language::Rust]);
    assert!(confirm(&r, Remember, &reviewed).is_err());
    // The new metadata still authorizes the original pinned release.
    assert_eq!(dispatch(&pinned.context()).as_deref(), Some(V1));
    change(&r, Remember)?;
    assert_eq!(saved(&r)?["generation"], 3);
    assert_eq!(selected(&r)?.version(), V1);
    Ok(())
}

#[test]
fn changes_during_compilation_prevent_both_probe_and_source_delivery() -> Test {
    for expired in [false, true] {
        let r = installed()?;
        change(&r, Prepare)?;
        change(&r, Remember)?;
        let owner = selected(&r)?;
        let counts = owner.counters();
        let (started, wait) = std::sync::mpsc::channel();
        let (resume, go) = std::sync::mpsc::channel();
        owner.after_compile(move || {
            started.send(()).expect("compiled");
            go.recv().expect("resume");
        });
        let handle = owner.context();
        let call = std::thread::spawn(move || dispatch(&handle));
        wait.recv_timeout(std::time::Duration::from_secs(20))?;
        if expired {
            let path = r.root.join(RUST_ID).join("trust.json");
            let mut trust: Trust = serde_json::from_slice(&fs::read(&path)?)?;
            let mut timestamp = r.body("timestamp.json")?;
            timestamp["expires"] = json!(PAST);
            trust.advance(Envelope::parse(
                &sign(&timestamp, &[&r.keys[1]]),
                "timestamp",
            )?)?;
            fs::write(path, local::encode(&trust)?)?;
        } else {
            change_exclusion(&r, RUST_ID, Some(discovery::Exclusion::Disabled))?;
            change_exclusion(&r, RUST_ID, None)?;
        }
        resume.send(())?;
        assert!(call.join().expect("call").is_none());
        assert!(!owner.is_active());
        assert_eq!(counts(), [1, 0, 0, 0]);
        assert_eq!(startup(&r)?.unavailable, [Language::Rust]);
        change(&r, Forget)?;
        assert!(saved(&r)?.get("saved_choice").is_none());
    }
    Ok(())
}

#[test]
fn saved_languages_are_independent_even_after_one_guest_fails() -> Test {
    let mut r = Repo::language()?;
    // This is a valid language archive but an invalid ABI implementation.
    let wasm = wat::parse_str(
        r#"(module
        (memory (export "memory") 1)
        (func (export "talos_language_abi_version") (result i32) i32.const 123)
        (func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)
        (func (export "talos_language_run") (param i32 i32) (result i64) unreachable))"#,
    )?;
    r.add_for(RUST_ID, V1, "portable", &language_archive(V1, wasm, |m| m)?)?;
    r.chain(1, 1, 1)?;
    r.install_online(V1)?;
    install_python(&r)?;
    let python = Language::Python;
    for operation in [Prepare, Remember] {
        let review = choice::preview(&r.root, python, operation, Default::default(), || false)?
            .approval_digest()?;
        assert!(confirm(&r, operation, &review).is_err());
        choice::apply(
            &r.root,
            python,
            operation,
            &review,
            Default::default(),
            || false,
        )?;
        change(&r, operation)?;
    }
    let choices = startup(&r)?;
    assert_eq!(choices.bindings.len(), 2);
    let binding = |lang| {
        choices
            .bindings
            .iter()
            .find(|b| b.language() == lang)
            .expect("assigned")
    };
    let py = binding(python);
    let rust = binding(Language::Rust);
    assert!(dispatch(&rust.context()).is_none());
    assert!(!rust.is_active());
    assert!(!py.is_initialized());
    let names = py
        .context()
        .with_symbols(|p| p.list_symbols("python", "", "", None))
        .ok_or("python")??;
    assert_eq!(names[0].name, "python");
    assert!(py.is_initialized() && py.is_active());
    assert_eq!(rust.counters()(), [1, 1, 0, 0]);
    assert_eq!(py.counters()(), [1, 1, 1, 0]);
    change_exclusion(&r, RUST_ID, Some(discovery::Exclusion::Disabled))?;
    let fresh = startup(&r)?;
    assert_eq!(fresh.unavailable, [Language::Rust]);
    assert_eq!(fresh.bindings.len(), 1);
    assert_eq!(fresh.bindings[0].language(), python);
    assert!(!fresh.bindings[0].is_initialized());
    Ok(())
}

#[test]
fn refreshing_a_saved_choice_retires_live_use_without_editing_either_language() -> Test {
    let mut r = installed()?;
    install_python(&r)?;
    change(&r, Prepare)?;
    change(&r, Remember)?;
    let current = fs::read(selection(&r))?;
    let python = r.root.join(Language::Python.id());
    let other = || -> Test<_> {
        Ok((
            fs::read(python.join("trust.json"))?,
            fs::read(python.join("selection.json"))?,
        ))
    };
    let original = other()?;
    let owner = bind(&r, &review(&r)?)?;
    let handle = owner.context();
    let targets = std::mem::replace(&mut r.targets, json!({}));
    r.chain(2, 2, 2)?;
    let withdrawal = r.review_refresh()?.approval_digest()?;
    assert_eq!(dispatch(&handle).as_deref(), Some(V1));
    r.update_trust(&withdrawal)?;
    assert!(dispatch(&handle).is_none());
    assert!(!owner.is_active());
    assert!(review(&r).is_err());
    assert_eq!(current, fs::read(selection(&r))?);
    r.targets = targets;
    r.chain(3, 3, 3)?;
    r.update_trust(&r.review_refresh()?.approval_digest()?)?;
    assert_eq!(current, fs::read(selection(&r))?);
    assert!(review(&r).is_ok());
    assert!(dispatch(&handle).is_none());
    assert_eq!(original, other()?);
    Ok(())
}
