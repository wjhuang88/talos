use super::super::transport::{language_file, language_file_with_tables};
use super::*;
use Language::{Python, Rust};
use talos_text::{HighlightProvider, LanguageId};

fn profile() -> Result<(tempfile::TempDir, PathBuf)> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path().canonicalize()?.join(".talos/release-languages");
    Ok((temp, dir))
}

fn write(dir: &Path, language: Language, bytes: &[u8]) -> Result<()> {
    install(dir, language, VERSION, || Ok(bytes.to_vec()), || Ok(()))
}

#[test]
fn replacement_validates_before_switch_and_handles_cancellation() -> Result<()> {
    let (_profile, dir) = profile()?;
    let file = path(&dir, Rust);
    let initial = language_file("rust", VERSION);
    let newer = language_file("rust", "0.3.2");
    assert_eq!(inventory(&dir).count(), 0);
    remove(&dir, Rust)?;
    assert!(!dir.exists());
    write(&dir, Rust, &initial)?;
    let mut wrong_abi = initial.clone();
    let pos = wrong_abi
        .windows(7)
        .position(|s| s == b"abi = 2")
        .expect("manifest");
    wrong_abi[pos + 6] = b'1';
    for invalid in [
        &initial[..initial.len() - 1],
        &language_file("python", VERSION),
        &newer,
        &wrong_abi,
        &language_file_with_tables("rust", VERSION, "(table 16385 funcref)"),
        &language_file_with_tables("rust", VERSION, "(table 1 funcref) (table 1 funcref)"),
        b"native",
        b"",
    ] {
        assert!(write(&dir, Rust, invalid).is_err());
        assert_eq!(fs::read(&file)?, initial);
    }
    assert!(install(&dir, Rust, VERSION, || anyhow::bail!("offline"), || Ok(())).is_err());
    assert!(
        install(
            &dir,
            Rust,
            "0.3.2",
            || Ok(newer.clone()),
            || -> Result<()> { anyhow::bail!("cancelled") }
        )
        .is_err()
    );
    assert_eq!(fs::read_dir(&dir)?.count(), 2);
    assert_eq!(fs::read(&file)?, initial);
    install(&dir, Rust, "0.3.2", || Ok(newer.clone()), || Ok(()))?;
    assert_eq!(fs::read(&file)?, newer);
    assert!(read(&dir, Rust, VERSION).is_err());
    write(&dir, Rust, &initial)?;
    assert_eq!(fs::read(&file)?, initial);
    assert!(!dir.with_file_name("bundles").exists());
    Ok(())
}

#[test]
fn updates_are_per_language_and_sessions_own_checked_bytes() -> Result<()> {
    let (_profile, dir) = profile()?;
    let rust = language_file("rust", VERSION);
    let python = language_file("python", VERSION);
    write(&dir, Rust, &rust)?;
    let busy = writer(&dir, Rust)?;
    assert!(remove(&dir, Rust).is_err());
    assert!(write(&dir, Rust, &rust).is_err());
    write(&dir, Python, &python)?;
    let guest = Binding::new(Rust, read(&dir, Rust, VERSION)?.expect("installed"));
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
    File::create(path(&dir, Rust))?.set_len(asset(Rust).1 as u64 + 1)?;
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
            version: VERSION.into(),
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
    let bytes = language_file("rust", VERSION);
    write(&dir, Rust, &bytes)?;
    check_dir(&root, true)?;
    let policy = root.join("discovery.json");
    let disabled = br#"{"schema_version":1,"exclusions":{"talos-language-rust":"disabled"}}"#;
    let removed = br#"{"schema_version":2,"exclusions":{"talos-language-rust":"removed"},"revisions":{"talos-language-rust":1,"talos-language-python":0}}"#;
    for data in [disabled.as_slice(), removed.as_slice()] {
        fs::write(&policy, data)?;
        assert!(enabled(&dir, Rust).is_err());
        assert!(enabled(&dir, Python).is_ok());
        assert!(install(&dir, Rust, VERSION, || panic!("no download"), || Ok(())).is_err());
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
    let bytes = language_file("python", VERSION);
    fs::write(&target, &bytes)?;
    check_dir(&dir, true)?;
    let reject = || {
        assert!(read(&dir, Python, VERSION).is_err());
        assert!(write(&dir, Python, &bytes).is_err());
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
