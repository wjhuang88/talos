use super::super::transport::{language_file, language_file_with_tables};
use super::*;
use Language::{Python, Rust};
use talos_text::{HighlightProvider, LanguageId};

fn profile() -> Result<(tempfile::TempDir, PathBuf)> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path().canonicalize()?.join(".talos/release-languages");
    Ok((temp, dir))
}

const PREVIEW: &str = "0.3.0";

// Seed a pre-upgrade profile without going through the new installer.
fn existing(dir: &Path, language: Language) -> Result<Vec<u8>> {
    check_dir(dir, true)?;
    let bytes = language_file(language.name(), PREVIEW);
    fs::write(path(dir, language), &bytes)?;
    Ok(bytes)
}

#[test]
fn only_existing_profiles_accept_unpinned_previews() -> Result<()> {
    let (_profile, dir) = profile()?;
    assert_eq!(inventory(&dir).count(), 0);
    remove(&dir, Rust)?;
    assert!(!dir.exists());
    for language in [Rust, Python] {
        let name = language.name();
        let initial = existing(&dir, language)?;
        let file = path(&dir, language);
        let saved = read(&dir, language)?.expect("existing file");
        assert_eq!(saved.version, PREVIEW);
        assert_eq!(fs::read(&file)?, initial);
        let newer = language_file(name, language.version());
        PortableArchive::read(&newer)?.release_guest()?;
        for bytes in [&initial, &newer] {
            for source in [Install::Restore, Install::Download] {
                assert!(
                    install(
                        &dir,
                        language,
                        source,
                        || Ok(bytes.clone()),
                        || -> Result<()> { panic!("must check pins before final approval") }
                    )
                    .is_err()
                );
                assert_eq!(fs::read(&file)?, initial);
            }
        }
        let mut wrong_abi = initial.clone();
        let pos = wrong_abi
            .windows(7)
            .position(|s| s == b"abi = 2")
            .expect("manifest");
        wrong_abi[pos + 6] = b'1';
        for invalid in [
            &initial[..initial.len() - 1],
            &language_file(if language == Rust { "python" } else { "rust" }, PREVIEW),
            &language_file(name, "0.3.1"),
            &newer,
            &wrong_abi,
            &language_file_with_tables(name, PREVIEW, "(table 16385 funcref)"),
            &language_file_with_tables(name, PREVIEW, "(table 1 funcref) (table 1 funcref)"),
            b"native",
            b"",
        ] {
            fs::write(&file, invalid)?;
            assert!(read(&dir, language).is_err());
            assert_eq!(fs::read(&file)?, invalid);
        }
        fs::write(&file, &initial)?;
        assert!(
            install(
                &dir,
                language,
                Install::Download,
                || anyhow::bail!("offline"),
                || Ok(())
            )
            .is_err()
        );
        assert_eq!(fs::read(&file)?, initial);
    }
    assert!(!dir.with_file_name("bundles").exists());
    Ok(())
}

#[test]
fn updates_are_per_language_and_sessions_own_checked_bytes() -> Result<()> {
    let (_profile, dir) = profile()?;
    existing(&dir, Rust)?;
    let busy = writer(&dir, Rust)?;
    assert!(remove(&dir, Rust).is_err());
    assert!(install(&dir, Rust, Install::Restore, || panic!("busy"), || Ok(())).is_err());
    let python = existing(&dir, Python)?;
    let guest = Binding::new(Rust, read(&dir, Rust)?.expect("installed"));
    let id = LanguageId::parse("rust").expect("rust");
    drop(busy);
    remove(&dir, Rust)?;
    assert!(guest.context.supports(&id));
    let result = guest
        .context
        .with_symbols(|p| p.list_symbols("rust", "fn foo() {}", "sample", None))
        .expect("live")
        .map_err(anyhow::Error::msg)?;
    assert_eq!(result[0].name, "rust");
    guest.context.deactivate();
    assert!(!guest.context.supports(&id));
    assert_eq!(fs::read(path(&dir, Python))?, python);
    File::create(path(&dir, Rust))?.set_len(Rust.asset().1 as u64 + 1)?;
    let state = inventory(&dir)
        .map(|(lang, p)| (lang, p.is_ok()))
        .collect::<Vec<_>>();
    assert_eq!(state, [(Rust, false), (Python, true)]);
    remove(&dir, Rust)?;
    remove(&dir, Rust)?;
    Ok(())
}

#[test]
fn first_use_failure_retires_the_session_binding() {
    let guest = Binding::new(
        Rust,
        Package {
            version: PREVIEW.into(),
            wasm: Vec::new(),
        },
    );
    let id = LanguageId::parse("rust").expect("rust");
    assert!(guest.context.supports(&id));
    let _ = guest.context.highlight(&id, "fn demo() {}");
    assert!(!guest.is_initialized());
    assert!(!guest.context.is_active());
    assert!(!guest.context.supports(&id));
}

#[test]
fn operator_exclusions_are_respected_without_touching_other_records() -> Result<()> {
    let (_profile, dir) = profile()?;
    let root = dir.with_file_name("bundles");
    existing(&dir, Rust)?;
    check_dir(&root, true)?;
    let policy = root.join("discovery.json");
    let disabled = br#"{"schema_version":1,"exclusions":{"talos-language-rust":"disabled"}}"#;
    let removed = br#"{"schema_version":2,"exclusions":{"talos-language-rust":"removed"},"revisions":{"talos-language-rust":1,"talos-language-python":0}}"#;
    for data in [disabled.as_slice(), removed.as_slice()] {
        fs::write(&policy, data)?;
        assert!(enabled(&dir, Rust).is_err());
        assert!(enabled(&dir, Python).is_ok());
        assert!(
            install(
                &dir,
                Rust,
                Install::Download,
                || panic!("no download"),
                || Ok(())
            )
            .is_err()
        );
        assert_eq!(fs::read(&policy)?, data);
    }
    fs::write(&policy, b"{")?;
    assert!(enabled(&dir, Rust).is_err());
    fs::remove_file(&policy)?;
    fs::write(root.join("discovery.pending"), b"")?;
    assert!(enabled(&dir, Python).is_err());
    remove(&dir, Rust)?;
    assert!(!path(&dir, Rust).exists());
    Ok(())
}

#[cfg(unix)]
#[test]
fn unsafe_local_paths_do_not_redirect_reads_writes_or_removal() -> Result<()> {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let (profile, dir) = profile()?;
    let target = profile.path().join("other");
    let bytes = language_file("python", PREVIEW);
    fs::write(&target, &bytes)?;
    check_dir(&dir, true)?;
    let reject = || {
        assert!(read(&dir, Python).is_err());
        assert!(
            install(
                &dir,
                Python,
                Install::Restore,
                || panic!("invalid path"),
                || Ok(())
            )
            .is_err()
        );
        assert!(remove(&dir, Python).is_err());
    };
    let file = path(&dir, Python);
    symlink(&target, &file)?;
    reject();
    fs::remove_file(&file)?;
    fs::hard_link(&target, &file)?;
    reject();
    fs::remove_file(&file)?;
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o777))?;
    reject();
    fs::remove_file(dir.join("python.lock"))?;
    fs::remove_dir(&dir)?;
    symlink(profile.path(), &dir)?;
    reject();
    assert_eq!(fs::read(target)?, bytes);
    Ok(())
}

#[cfg(any(unix, windows))]
#[test]
fn go_recovery_rejects_hard_links_to_source_target_and_lock() -> Result<()> {
    let (profile, dir) = profile()?;
    check_dir(&dir, true)?;
    let original = profile.path().join("original");
    fs::write(&original, b"unchanged")?;
    let alias = profile.path().join("alias");
    fs::hard_link(&original, &alias)?;
    let error =
        restore(&dir, Language::Go, &alias, &CancellationToken::new()).expect_err("linked source");
    assert!(error.to_string().contains("linked file"));
    let target = path(&dir, Language::Go);
    assert!(!target.exists());
    fs::hard_link(&original, &target)?;
    assert!(remove(&dir, Language::Go).is_err());
    assert!(
        install(
            &dir,
            Language::Go,
            Install::Restore,
            || panic!("no fetch"),
            || Ok(())
        )
        .is_err()
    );
    let lock = dir.join("go.lock");
    fs::remove_file(&lock)?;
    fs::hard_link(&original, &lock)?;
    assert!(writer(&dir, Language::Go).is_err());
    assert_eq!(fs::read(&original)?, b"unchanged");
    Ok(())
}

#[cfg(windows)]
#[test]
fn go_recovery_rejects_remote_devices_and_streams_before_creating_a_store() -> Result<()> {
    let (_profile, dir) = profile()?;
    for path in [
        r"\\server\share\package.tbnd",
        r"\\?\UNC\server\share\go",
        r"\\.\pipe\go",
        r"C:\go.tbnd:extra",
    ] {
        assert!(
            restore(
                &dir,
                Language::Go,
                Path::new(path),
                &CancellationToken::new()
            )
            .is_err()
        );
        assert!(!dir.exists());
    }
    Ok(())
}

#[test]
fn pinned_recovery_checks_policy_cancellation_and_writer_before_switch() -> Result<()> {
    for &language in Language::ALL {
        check_recovery(language)?;
    }
    Ok(())
}

fn check_recovery(language: Language) -> Result<()> {
    let (profile, dir) = profile()?;
    let preview = language_file(language.name(), language.version());
    // A structurally valid guest with the right language and version is insufficient.
    PortableArchive::read(&preview)?.release_guest()?;
    assert!(language.pinned_version(&preview).is_none());
    let target = path(&dir, language);
    let from = profile.path().join("copy.tbnd");
    let token = CancellationToken::new();
    let try_restore = || restore(&dir, language, &from, &token);
    fs::write(&from, &preview)?;
    check_dir(&dir, true)?;
    fs::write(&target, b"original")?;
    assert!(try_restore().is_err());
    assert!(read(&dir, language).is_err());
    File::create(&from)?.set_len(language.asset().1 as u64 + 1)?;
    assert!(try_restore().is_err());
    File::create(&from)?.set_len(language.asset().1 as u64)?;
    assert!(try_restore().is_err());
    let busy = writer(&dir, language)?;
    assert!(
        try_restore()
            .expect_err("busy")
            .to_string()
            .contains("in progress")
    );
    assert!(remove(&dir, language).is_err());
    drop(busy);
    let root = dir.with_file_name("bundles");
    check_dir(&root, true)?;
    let policy = root.join("discovery.json");
    for contents in [
        r#"{"schema_version":1,"exclusions":{"DIRECT_ID":"disabled"}}"#,
        r#"{"schema_version":2,"exclusions":{"DIRECT_ID":"removed"},"revisions":{"talos-language-rust":0,"talos-language-python":1}}"#,
        r#"{"schema_version":2,"exclusions":{},"revisions":{"talos-language-rust":0,"talos-language-python":1,"talos-language-go":0}}"#,
        "{",
    ] {
        let contents = contents.replace("DIRECT_ID", language.id());
        fs::write(&policy, &contents)?;
        assert!(enabled(&dir, language).is_err());
        assert!(
            install(
                &dir,
                language,
                Install::Download,
                || panic!("no fetch"),
                || Ok(())
            )
            .is_err()
        );
        assert_eq!(fs::read_to_string(&policy)?, contents);
    }
    fs::remove_file(&policy)?;
    let pending = root.join("discovery.pending");
    fs::write(&pending, b"")?;
    assert!(enabled(&dir, language).is_err());
    fs::remove_file(pending)?;
    assert!(enabled(&dir, language).is_ok());
    token.cancel();
    assert!(
        try_restore()
            .expect_err("cancelled")
            .to_string()
            .contains("cancelled")
    );
    assert_eq!(fs::read(target)?, b"original");
    Ok(())
}
