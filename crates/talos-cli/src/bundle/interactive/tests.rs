use super::*;
use crate::session_transition::{attach_session_plugins, register_generation_bound_sender};
use std::sync::Barrier;

fn context() -> SessionPlugins {
    SessionPlugins {
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        computer: None,
        retired: Default::default(),
        languages: None,
        sources: Arc::from([]),
        loaded: Arc::from([]),
    }
}

struct Live {
    session: Session,
    _actor: mpsc::Receiver<SessionOp>,
    _watch: watch::Receiver<Sender>,
}

fn live(root: PathBuf, plugins: SessionPlugins) -> Live {
    let (origin, actor) = mpsc::channel(1);
    register_generation_bound_sender(&origin, 7);
    attach_session_plugins(&origin, plugins.clone());
    let (route, receiver) = watch::channel(origin.clone());
    Live {
        session: Session {
            default_store: false,
            origin,
            plugins,
            root,
            route,
            cancel: CancellationToken::new(),
        },
        _actor: actor,
        _watch: receiver,
    }
}

#[test]
fn earlier_replacement_retirement_and_shutdown_invalidate_the_choice() {
    let (next, _actor) = mpsc::channel(1);
    register_generation_bound_sender(&next, 7);
    attach_session_plugins(&next, context());
    for case in [
        "reused generation",
        "retired",
        "detached",
        "cancelled",
        "shutdown",
        "closed",
    ] {
        let active = live(PathBuf::new(), context());
        let session = &active.session;
        assert!(session.current());
        match case {
            "reused generation" => {
                session.route.send_replace(next.clone());
            }
            "retired" => *session.plugins.retired.lock().expect("retirement") = true,
            "detached" => attach_session_plugins(&session.origin, context()),
            "cancelled" => session.stop(),
            "shutdown" => drop(active._watch),
            _ => drop(active._actor),
        }
        assert!(session.permit().is_err(), "{case}");
    }
}

#[test]
fn publication_keeps_the_original_sender_and_blocks_late_cancellation() {
    for replace in [true, false] {
        let active = live(PathBuf::new(), context());
        let session = &active.session;
        let (next, _actor) = mpsc::channel(1);
        register_generation_bound_sender(&next, 7);
        attach_session_plugins(&next, context());
        let barrier = Barrier::new(2);
        std::thread::scope(|scope| {
            let guard = session.permit().expect("publication");
            let thread = scope.spawn(|| {
                barrier.wait();
                if replace {
                    session.route.send_replace(next.clone());
                } else {
                    session.stop();
                }
            });
            barrier.wait();
            assert!(guard.0.same_channel(&session.origin));
            assert!(!session.cancel.is_cancelled());
            assert!(!thread.is_finished());
            drop(guard);
        });
        assert!(!session.current());
    }
}

#[test]
fn bound_alternate_id_survives_guest_failure_and_unbound_language_follows_build()
-> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?.join("store");
    let (routes, stop) = crate::language_routing::integration::failing_rust(tmp.path());
    let active = live(
        root.clone(),
        SessionPlugins {
            languages: Some(routes.clone()),
            ..context()
        },
    );
    let session = &active.session;
    assert!(!session.current());
    routes.publish();
    let (text, builtin, offer) = session.local(Language::Rust)?;
    assert!(text.contains("bound to other-rust"), "{text}");
    assert!(!builtin && offer.is_none());
    let rust = LanguageId::parse("rust").expect("rust");
    assert!(routes.context.supports(&rust));
    assert_eq!(
        routes.context.highlight(&rust, "fn f() {}"),
        talos_text::HighlightResult::PlainText
    );
    let (text, builtin, offer) = session.local(Language::Rust)?;
    assert!(text.contains("bound to other-rust"), "{text}");
    assert!(!builtin && offer.is_none());
    stop();
    let (text, builtin, offer) = session.local(Language::Rust)?;
    assert!(text.contains("other-rust stopped"), "{text}");
    assert!(!builtin && offer.is_none());
    let (text, builtin, offer) = session.local(Language::Python)?;
    assert!(offer.is_none());
    let python = LanguageId::parse("python").expect("python");
    assert_eq!(
        builtin,
        talos_text::BuiltinHighlighter::symbol_only().supports(&python)
    );
    assert!(
        text.contains(if builtin {
            "Built-in"
        } else {
            "No local provider"
        }),
        "{text}"
    );
    routes.retire();
    assert!(!session.current());
    assert!(!root.exists());
    Ok(())
}

#[tokio::test]
async fn missing_session_and_unrecognized_language_are_local_reports() {
    let (origin, _actor) = mpsc::channel(1);
    let (route, _watch) = watch::channel(origin);
    let mut request = handler(route);
    for (name, expected) in [
        ("python", "Session information unavailable"),
        ("rs", "Use /language rust"),
        ("c++", "talos diagnostics languages"),
        ("c-sharp", "Session information unavailable"),
        ("sh", "talos diagnostics languages"),
        ("zsh", "talos diagnostics languages"),
        ("powershell", "Session information unavailable"),
        ("md", "talos diagnostics languages"),
        ("markdown", "Session information unavailable"),
        ("js", "talos diagnostics languages"),
        ("mjs", "talos diagnostics languages"),
        ("javascript", "Session information unavailable"),
        ("tsx", "talos diagnostics languages"),
        ("typescript", "Session information unavailable"),
    ] {
        let page = request(name, false).pages.recv().await.expect("report");
        assert!(page.text.contains(expected));
        assert!(page.choices.is_empty() && page.reply.is_none());
    }
}

#[tokio::test]
async fn reviewed_snapshot_can_retain_an_older_package() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?.join("store");
    let live = live(root.clone(), context());
    for language in [Language::Rust, Language::Python] {
        let (text, _, offer) = live.session.local(language)?;
        assert!(text.contains("No approved official package") && offer.is_none());
    }
    assert!(!root.exists());
    let configure = |language, sites| {
        let mut client = Client::default();
        let _fetch = live.session.transport(
            &mut client,
            sites,
            language,
            "0.3.0",
            ResolutionLimits::default(),
        )?;
        Ok::<_, Error>(())
    };
    let rust = "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-rust-v0.3.1/";
    let python = "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-python-v0.3.1/";
    let direct = "https://plugins.example.org/repository-v2/";
    let mirror = "https://mirror.example.org/repository/";
    configure(Language::Rust, (rust, None))?;
    configure(
        Language::Rust,
        (
            "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-rust-v0.3.0/",
            None,
        ),
    )?;
    configure(Language::Python, (python, None))?;
    configure(Language::Rust, (direct, None))?;
    configure(Language::Python, (direct, Some(mirror)))?;
    for sites in [
        (python, None),
        (rust, Some(direct)),
        (direct, Some(rust)),
        (
            "https://github.com/other/talos-plugins/releases/download/bundle-talos-language-rust-v0.3.1/",
            None,
        ),
        (
            "https://github.com/wjhuang88/talos/releases/download/bundle-talos-language-rust-v0.3.1/",
            None,
        ),
        (
            "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-rust-v0.03.1/",
            None,
        ),
        (
            "https://github.com/wjhuang88/talos-plugins/releases/latest/",
            None,
        ),
        (
            "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-rust-v0.3.1/other-v0.3.0/",
            None,
        ),
    ] {
        assert!(configure(Language::Rust, sites).is_err(), "{sites:?}");
    }
    Ok(())
}

#[test]
fn direct_offer_requires_a_separate_choice_in_the_default_profile() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?.join("bundles");
    let mut active = live(root.clone(), context());
    let (_, _, custom) = active.session.local(Language::Rust)?;
    assert!(custom.is_none());
    let default = Some(root.clone());
    for choice in [None, Some(root.clone())] {
        let (selected, is_default) =
            session_store(choice, default.clone()).expect("default profile");
        assert_eq!(selected, root);
        active.session.default_store = is_default;
        assert!(matches!(
            active.session.local(Language::Rust)?.2,
            Some(Offer::Direct)
        ));
    }
    let other = root.with_file_name("custom");
    assert_eq!(
        session_store(Some(other.clone()), default),
        Some((other, false))
    );
    let (text, builtin, offer) = active.session.local(Language::Rust)?;
    assert!(matches!(offer, Some(Offer::Direct)));
    assert!(text.contains("without publisher verification"));
    let (tx, mut rx) = mpsc::unbounded_channel();
    let dialog = Dialog {
        session: Arc::new(active.session),
        pages: tx,
        language: Language::Rust,
        suppressed: Default::default(),
    };
    std::thread::scope(|scope| {
        let work = scope.spawn(|| dialog.run(false));
        if builtin {
            let first = rx.blocking_recv().expect("local info");
            assert_eq!(first.choices, [Choice::External]);
            first
                .reply
                .expect("reply")
                .send(Choice::External)
                .expect("local click");
        }
        let page = rx.blocking_recv().expect("direct choice");
        assert_eq!(page.choices, [Choice::Install]);
        assert!(page.text.contains("https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-rust-v0.3.2/"));
        assert!(
            page.text.contains("future sessions")
                && page.text.contains("no publisher verification")
        );
        drop(page);
        assert!(work.join().expect("worker").is_err());
    });
    assert!(dialog.run(false)?.contains("Skipped"));
    assert!(!root.exists() && !root.with_file_name("release-languages").exists());
    Ok(())
}

#[test]
fn direct_only_languages_require_complete_local_absence_and_individual_confirmation()
-> anyhow::Result<()> {
    for &language in Language::ALL {
        if SignedLanguage::from_name(language.name()).is_none() {
            check_direct_offer(language)?;
        }
    }
    Ok(())
}

fn check_direct_offer(language: Language) -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?.join("bundles");
    let mut active = live(root.clone(), context());
    assert!(active.session.local(language)?.2.is_none());
    active.session.default_store = true;
    let (_, builtin, offer) = active.session.local(language)?;
    assert!(matches!(offer, Some(Offer::Direct)));
    let (pages, mut rx) = mpsc::unbounded_channel();
    let dialog = Dialog {
        session: Arc::new(active.session),
        pages,
        language,
        suppressed: Default::default(),
    };
    for retry in [false, true] {
        std::thread::scope(|scope| {
            let work = scope.spawn(|| dialog.run(retry));
            if builtin {
                let first = rx.blocking_recv().expect("built-in");
                assert_eq!(first.choices, [Choice::External]);
                first
                    .reply
                    .expect("reply")
                    .send(Choice::External)
                    .expect("local choice");
            }
            let page = rx.blocking_recv().expect("direct confirmation");
            assert_eq!(page.choices, [Choice::Install]);
            assert!(page.text.contains(&format!(
                "bundle-{}-v{}/",
                language.id(),
                language.version()
            )));
            assert!(page.text.contains("no publisher verification"));
            assert!(page.text.contains("matching source"));
            drop(page);
            assert!(work.join().expect("worker").is_err());
        });
        assert!(dialog.run(false)?.contains("Skipped"));
    }
    assert!(!root.exists() && !root.with_file_name("release-languages").exists());
    let mut plugins = context();
    plugins.sources = Arc::from([discovery::Source::BuiltIn(language.id().into())]);
    let mut conflict = live(root.clone(), plugins);
    conflict.session.default_store = true;
    assert!(conflict.session.local(language)?.2.is_none());
    std::fs::create_dir(&root)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700))?;
    }
    assert!(matches!(
        dialog.session.local(language)?.2,
        Some(Offer::Direct)
    ));
    let managed = root.join(language.id());
    std::fs::create_dir(&managed)?;
    let (text, _, offer) = dialog.session.local(language)?;
    assert!(offer.is_none() && text.contains("Managed entry"), "{text}");
    assert!(!text.contains("bundle session") && !text.contains("--use-language"));
    std::fs::remove_dir(managed)?;
    for contents in [
        r#"{"schema_version":1,"exclusions":{"talos-language-go":"disabled"}}"#,
        r#"{"schema_version":1,"exclusions":{"talos-language-go":"removed"}}"#,
        "{",
    ] {
        std::fs::write(
            root.join("discovery.json"),
            contents.replace("talos-language-go", language.id()),
        )?;
        let (text, _, offer) = dialog.session.local(language)?;
        assert!(offer.is_none(), "{text}");
        if contents.contains("disabled") {
            assert!(text.contains("Disabled by local policy"), "{text}");
        } else if contents.contains("removed") {
            assert!(text.contains("Removal recorded"), "{text}");
        }
    }
    Ok(())
}
