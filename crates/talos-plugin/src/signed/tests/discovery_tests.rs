use super::*;
use discovery::{Evidence, Exclusion, Issue, Kind, Report, Row, Source, inspect};
use std::collections::BTreeMap;

fn row<'a>(report: &'a Report, id: &str) -> &'a Row {
    report
        .rows
        .iter()
        .find(|r| r.bundle_id.as_deref() == Some(id))
        .expect("reported Bundle")
}

pub(super) fn capture(path: &Path) -> Test<BTreeMap<PathBuf, Vec<u8>>> {
    let mut snapshot = BTreeMap::new();
    for entry in fs::read_dir(path)? {
        let path = entry?.path();
        if path.is_dir() {
            snapshot.extend(capture(&path)?);
            snapshot.insert(path, vec![]);
        } else {
            snapshot.insert(path.clone(), fs::read(path)?);
        }
    }
    Ok(snapshot)
}

#[test]
fn absence_policy_reinstall_upgrade_and_rollback_remain_read_only() -> Test {
    let repo = Repo::new()?;
    let scan = || inspect(&repo.root, None, || false);
    let clean = scan();
    assert!(clean.managed_only && clean.issues.is_empty());
    assert_eq!(clean.rows.len(), 2);
    assert!(
        clean
            .rows
            .iter()
            .all(|r| r.evidence == Evidence::Missing && r.loaded.is_none())
    );
    assert!(!repo.root.exists());
    local::mkdir(&repo.root)?;
    let policy = repo.root.join("discovery.json");
    let data = br#"{"schema_version":1,"exclusions":{"test-languages":"removed","talos-language-python":"disabled"}}"#;
    fs::write(&policy, data)?;
    assert_eq!(row(&scan(), ID).evidence, Evidence::Missing);
    assert_eq!(row(&scan(), ID).exclusion, Some(Exclusion::Removed));
    assert_eq!(
        row(&scan(), "talos-language-python").exclusion,
        Some(Exclusion::Disabled)
    );
    for (action, expected) in [
        (Action::Install(V1), V1),
        (Action::Install(V2), V2),
        (Action::Install(V2), V2),
        (Action::Rollback, V1),
    ] {
        repo.apply(action)?;
        let before = capture(&repo.root)?;
        let report = scan();
        assert!(report.issues.is_empty(), "{report:?}");
        let item = row(&report, ID);
        assert_eq!(item.evidence, Evidence::Verified);
        assert_eq!(item.source, Kind::Managed);
        assert_eq!(item.component_id.as_deref(), Some("rust"));
        assert_eq!(item.carrier, Some("wasm"));
        assert_eq!(item.version.as_deref(), Some(expected));
        assert_eq!(item.exclusion, Some(Exclusion::Removed));
        assert_eq!(item.eligible, Some(false));
        assert_eq!(scan(), report);
        assert_eq!(before, capture(&repo.root)?);
        assert_eq!(fs::read(&policy)?, data);
    }
    fs::write(
        &policy,
        br#"{"schema_version":1,"exclusions":{"test-languages":"disabled"}}"#,
    )?;
    assert_eq!(row(&scan(), ID).exclusion, Some(Exclusion::Disabled));
    fs::remove_file(policy)?;
    assert_eq!(row(&scan(), ID).eligible, Some(true));
    Ok(())
}

#[test]
fn busy_interrupted_missing_and_corrupt_are_distinct_and_isolated() -> Test {
    let repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    let scan = || inspect(&repo.root, Some(&[]), || false);
    let lock = local::lock(&repo.root, ID)?;
    assert_eq!(row(&scan(), ID).evidence, Evidence::Busy);
    drop(lock);
    let pending = repo.base().join("selection.pending");
    fs::write(&pending, b"unpublished")?;
    assert_eq!(row(&scan(), ID).evidence, Evidence::Incomplete);
    assert_eq!(fs::read(&pending)?, b"unpublished");
    fs::remove_file(pending)?;
    let other = repo.root.join("broken");
    local::mkdir(&other)?;
    assert_eq!(row(&scan(), "broken").evidence, Evidence::Incomplete);
    assert!(!other.join("install.lock").exists());
    drop(local::lock(&repo.root, "broken")?);
    fs::write(other.join("trust.json"), b"private-raw-data")?;
    let before = capture(&repo.root)?;
    let report = scan();
    assert!(report.issues.contains(&Issue::Package));
    assert_eq!(row(&report, "broken").evidence, Evidence::Invalid);
    assert_eq!(row(&report, ID).evidence, Evidence::Verified);
    assert_eq!(row(&report, ID).loaded, Some(false));
    assert!(
        report.rows.iter().all(|r| r.eligible.is_none()
            && r.conflict.is_none()
            && r.evidence != Evidence::Missing)
    );
    let json = serde_json::to_string(&report)?;
    assert!(
        !json.contains("private-raw-data") && !json.contains("mirror") && !json.contains("store")
    );
    assert_eq!(before, capture(&repo.root)?);
    let version = repo.base().join("versions").join(V1);
    fs::write(version.join("bundle.tbnd"), b"corrupt")?;
    let broken = scan();
    assert_eq!(row(&broken, ID).evidence, Evidence::Invalid);
    assert_eq!(row(&broken, ID).version, None);
    fs::remove_file(version.join("receipt.json"))?;
    assert_eq!(row(&scan(), ID).evidence, Evidence::Incomplete);
    fs::remove_file(repo.base().join("install.lock"))?;
    assert_eq!(row(&scan(), ID).evidence, Evidence::Incomplete);
    assert!(!repo.base().join("install.lock").exists());
    Ok(())
}

#[test]
fn invalid_policy_never_becomes_approval_or_absence() -> Test {
    let repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    let path = repo.root.join("discovery.json");
    for value in [
        r#"{"schema_version":1,"exclusions":{},"exclusions":{}}"#,
        r#"{"schema_version":1,"schema_version":1,"exclusions":{}}"#,
        r#"{"schema_version":1,"exclusions":{"a":"disabled","\u0061":"removed"}}"#,
        r#"{"schema_version":2,"exclusions":{}}"#,
        r#"{"schema_version":1,"exclusions":{"con":"removed"}}"#,
        r#"{"schema_version":1,"exclusions":{"../unsafe":"disabled"}}"#,
        r#"{"schema_version":1,"exclusions":{"a":"enabled"}}"#,
        r#"{"schema_version":1,"exclusions":{},"source":"sensitive"}"#,
        r#"{"schema_version":1}"#,
    ] {
        fs::write(&path, value)?;
        let report = inspect(&repo.root, None, || false);
        assert!(report.issues.contains(&Issue::Policy), "{value}");
        assert_eq!(row(&report, ID).version.as_deref(), Some(V1));
        assert!(
            report
                .rows
                .iter()
                .all(|r| r.eligible.is_none() && r.evidence != Evidence::Missing)
        );
        assert!(!serde_json::to_string(&report)?.contains("sensitive"));
    }
    Ok(())
}

#[test]
fn authenticated_withdrawal_expiration_and_bad_signatures() -> Test {
    let mut repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    let scan = |repo: &Repo| inspect(&repo.root, None, || false);
    let path = repo.base().join("trust.json");
    let old = fs::read(&path)?;
    let mut trust: Trust = serde_json::from_slice(&old)?;
    let mut time = repo.body("timestamp.json")?;
    time["expires"] = json!(PAST);
    trust.advance(Envelope::parse(
        &sign(&time, &[&repo.keys[1]]),
        "timestamp",
    )?)?;
    fs::write(&path, local::encode(&trust)?)?;
    assert_eq!(row(&scan(&repo), ID).evidence, Evidence::Expired);
    trust.advance(Envelope::parse(
        &sign(&time, &[&repo.keys[2]]),
        "timestamp",
    )?)?;
    fs::write(&path, local::encode(&trust)?)?;
    assert_eq!(row(&scan(&repo), ID).evidence, Evidence::Invalid);
    fs::write(&path, old)?;
    repo.targets = json!({});
    repo.chain(2, 2, 2)?;
    assert!(matches!(
        repo.apply(Action::Install(V1)),
        Err(Error::Ineligible)
    ));
    assert_eq!(row(&scan(&repo), ID).evidence, Evidence::Withdrawn);
    Ok(())
}

#[test]
fn same_version_different_signed_bytes_fail_without_a_withdrawal() -> Test {
    let mut repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    let original = archive(V1)?;
    let len = u32::from_le_bytes(original[8..12].try_into()?) as usize;
    let manifest = std::str::from_utf8(&original[16..16 + len])?;
    let replacement = tbnd(&format!("{manifest}\n"), &module()?);
    crate::archive::PortableArchive::read(&replacement)?;
    assert_ne!(digest(&original), digest(&replacement));
    repo.add(V1, "portable", &replacement)?;
    repo.chain(2, 2, 2)?;
    assert!(matches!(
        repo.apply(Action::Install(V1)),
        Err(Error::Conflict)
    ));
    let report = inspect(&repo.root, None, || false);
    assert!(report.issues.contains(&Issue::Package));
    assert_eq!(row(&report, ID).evidence, Evidence::Invalid);
    assert_eq!(row(&report, ID).version, None);
    assert_eq!(row(&report, ID).eligible, None);
    assert_eq!(repo.status()?.eligibility, "withdrawn");
    Ok(())
}

#[test]
fn canonical_source_deduplication_and_conflicts_are_order_independent() -> Test {
    let repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    let explicit = |directory, loaded| Source::Explicit {
        directory,
        component: "rust".into(),
        version: V1.into(),
        loaded,
    };
    let mut sources = vec![
        explicit(repo.source.clone(), false),
        explicit(repo.source.join("."), true),
        explicit(repo.source.join("targets"), true),
        Source::BuiltIn("rust".into()),
        Source::BuiltIn("rust".into()),
        Source::BuiltIn("language.rust".into()),
    ];
    let run = |s: &[Source]| inspect(&repo.root, Some(s), || false);
    let report = run(&sources);
    assert!(report.issues.is_empty());
    sources.reverse();
    assert_eq!(report, run(&sources));
    let rust = report
        .rows
        .iter()
        .filter(|r| r.component_id.as_deref() == Some("rust"))
        .collect::<Vec<_>>();
    assert_eq!(rust.len(), 4);
    assert!(rust.iter().all(|r| r.conflict == Some(true)));
    assert_eq!(rust.iter().filter(|r| r.loaded == Some(true)).count(), 3);
    assert_eq!(row(&report, ID).eligible, Some(false));
    assert!(
        report.rows.iter().any(
            |r| r.component_id.as_deref() == Some("language.rust") && r.conflict == Some(false)
        )
    );
    let bad = run(&[Source::BuiltIn("private\nname".into())]);
    assert!(bad.issues.contains(&Issue::Source));
    assert!(!serde_json::to_string(&bad)?.contains("private"));
    Ok(())
}

#[test]
fn explicit_directories_preserve_distinct_case_on_case_sensitive_volumes() -> Test {
    let repo = Repo::new()?;
    let upper = repo.source.join("Package");
    let lower = repo.source.join("package");
    fs::create_dir(&upper)?;
    let distinct = match fs::create_dir(&lower) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => false,
        Err(error) => return Err(error.into()),
    };
    let mut sources = [upper, lower].map(|directory| Source::Explicit {
        directory,
        component: "demo".into(),
        version: V1.into(),
        loaded: true,
    });
    let first = inspect(&repo.root, Some(&sources), || false);
    sources.reverse();
    assert_eq!(first, inspect(&repo.root, Some(&sources), || false));
    assert!(first.issues.is_empty(), "{first:?}");
    let rows = first
        .rows
        .iter()
        .filter(|r| r.source == Kind::Explicit)
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), if distinct { 2 } else { 1 });
    assert!(rows.iter().all(|row| row.conflict == Some(distinct)));
    Ok(())
}

#[test]
fn policy_entry_directory_and_combined_host_limits() -> Test {
    let repo = Repo::new()?;
    local::mkdir(&repo.root)?;
    let policy = repo.root.join("discovery.json");
    let exclusions = |count| {
        (0..count)
            .map(|i| (format!("p{i}"), "removed"))
            .collect::<BTreeMap<_, _>>()
    };
    let mut text = json!({"schema_version":1,"exclusions": exclusions(64)}).to_string();
    let scan = || inspect(&repo.root, None, || false);
    text.push_str(&" ".repeat(16384 - text.len()));
    fs::write(&policy, &text)?;
    assert_eq!(scan().rows.len(), 66);
    text.push(' ');
    fs::write(&policy, text)?;
    assert!(scan().issues.contains(&Issue::Policy));
    fs::write(
        &policy,
        json!({"schema_version":1,"exclusions": exclusions(65)}).to_string(),
    )?;
    assert!(scan().issues.contains(&Issue::Policy));
    fs::write(&policy, br#"{"schema_version":1,"exclusions":{}}"#)?;
    let mut sources = (0..63)
        .map(|i| Source::BuiltIn(format!("p{i}")))
        .collect::<Vec<_>>();
    sources.push(Source::Explicit {
        directory: repo.source.clone(),
        component: "e".into(),
        version: V1.into(),
        loaded: true,
    });
    assert_eq!(inspect(&repo.root, Some(&sources), || false).rows.len(), 66);
    sources.push(Source::BuiltIn("p0".into()));
    assert!(
        inspect(&repo.root, Some(&sources), || false)
            .issues
            .contains(&Issue::Sources)
    );
    for i in 0..64 {
        local::mkdir(&repo.root.join(format!("id-{i}")))?;
    }
    assert_eq!(scan().rows.len(), 66);
    local::mkdir(&repo.root.join("INVALID-NAME"))?;
    let overflow = scan();
    assert!(overflow.issues.contains(&Issue::Candidates) && overflow.rows.is_empty());
    Ok(())
}

#[cfg(unix)]
#[test]
fn aliases_invalid_names_and_unsafe_roots_are_redacted() -> Test {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let repo = Repo::new()?;
    local::mkdir(&repo.root)?;
    symlink(&repo.source, repo.root.join("alias"))?;
    symlink(&repo.source, repo.root.join("discovery.json"))?;
    fs::write(repo.root.join("sensitive\nname"), b"")?;
    let report = inspect(&repo.root, None, || false);
    assert!(report.issues.contains(&Issue::Inventory) && report.issues.contains(&Issue::Policy));
    assert_eq!(row(&report, "alias").evidence, Evidence::Invalid);
    assert!(!serde_json::to_string(&report)?.contains("sensitive"));
    fs::set_permissions(&repo.root, fs::Permissions::from_mode(0o755))?;
    assert!(
        inspect(&repo.root, None, || false)
            .issues
            .contains(&Issue::Inventory)
    );
    Ok(())
}

#[test]
fn aggregate_reads_include_rechecks_and_failed_verification() -> Test {
    use discovery::{Budget, scan};
    use std::time::Duration;
    let repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    let before = capture(&repo.root)?;
    let total = before
        .iter()
        .map(|(path, bytes)| {
            if path.ends_with("selection.json") || path.ends_with("trust.json") {
                bytes.len() * 2
            } else {
                bytes.len()
            }
        })
        .sum::<usize>();
    let bytes = archive(V1)?;
    let expanded = u32::from_le_bytes(bytes[8..12].try_into()?) as usize + module()?.len();
    let run = |read, expand| {
        scan(
            &repo.root,
            None,
            &|| false,
            Budget::new(read, expand),
            Duration::from_secs(30),
        )
    };
    assert!(run(total, expanded).issues.is_empty());
    assert!(run(total - 1, expanded).issues.contains(&Issue::Budget));
    assert!(run(total, expanded - 1).issues.contains(&Issue::Budget));
    assert!(
        scan(
            &repo.root,
            None,
            &|| false,
            Budget::new(total, expanded),
            Duration::ZERO
        )
        .issues
        .contains(&Issue::Cancelled)
    );
    let ticks = std::cell::Cell::new(0);
    let stopped = inspect(&repo.root, None, || {
        ticks.set(ticks.get() + 1);
        ticks.get() >= 20
    });
    assert!(stopped.issues.contains(&Issue::Cancelled));
    assert!(stopped.rows.iter().all(|r| r.eligible.is_none()));
    assert_eq!(before, capture(&repo.root)?);
    Ok(())
}

#[test]
fn changing_policy_and_selection_while_scanning_suppresses_eligibility() -> Test {
    use discovery::{Budget, scan};
    use std::time::Duration;
    let repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    let policy = repo.root.join("discovery.json");
    fs::write(
        &policy,
        br#"{"schema_version":1,"exclusions":{"test-languages":"disabled"}}"#,
    )?;
    let change = |path: PathBuf, bytes: &'static [u8]| {
        let mut budget = Budget::new(1024 * 1024, 1024 * 1024);
        let root = repo.root.clone();
        budget.after_sources = Some(Box::new(move || {
            assert!(matches!(local::lock(&root, ID), Err(Error::Busy)));
            fs::write(&path, bytes).expect("change observed record");
        }));
        let sources = [Source::Explicit {
            directory: repo.source.clone(),
            component: "explicit".into(),
            version: V1.into(),
            loaded: true,
        }];
        scan(
            &repo.root,
            Some(&sources),
            &|| false,
            budget,
            Duration::from_secs(30),
        )
    };
    let report = change(policy, br#"{"schema_version":1,"exclusions":{}}"#);
    assert!(report.issues.contains(&Issue::Changed));
    assert_eq!(row(&report, ID).eligible, None);
    assert_eq!(row(&report, ID).exclusion, None);
    assert!(report.rows.iter().any(|row| row.source == Kind::Explicit));
    let report = change(repo.base().join("selection.json"), b"changed");
    assert!(report.issues.contains(&Issue::Changed));
    assert_eq!(row(&report, ID).evidence, Evidence::Busy);
    assert_eq!(row(&report, ID).version, None);
    Ok(())
}

#[test]
fn authenticated_incompatible_module_is_distinct_from_bad_bytes() -> Test {
    let mut repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    let root = repo.base();
    let version = root.join("versions").join(V1);
    let seed = archive(V1)?;
    let len = u32::from_le_bytes(seed[8..12].try_into()?) as usize;
    let manifest = std::str::from_utf8(&seed[16..16 + len])?;
    let wasm = module()?;
    let incompatible = wat::parse_str("(module (memory (export \"memory\") 1))")?;
    let build = |data: &[u8]| {
        let changed = manifest.replace(&digest(&wasm), &digest(data)).replace(
            &format!("size = {}", wasm.len()),
            &format!("size = {}", data.len()),
        );
        tbnd(&changed, data)
    };
    for (i, (payload, state)) in [
        (build(&incompatible), Evidence::Unsupported),
        (
            tbnd(&manifest.replace("abi = 2", "abi = 999"), &wasm),
            Evidence::Unsupported,
        ),
        (
            tbnd(
                &manifest.replace("carrier = \"wasm\"", "carrier = \"native\""),
                &wasm,
            ),
            Evidence::Unsupported,
        ),
        (build(b"not-wasm"), Evidence::Invalid),
        (
            tbnd(&manifest.replace(&digest(&wasm), &"0".repeat(64)), &wasm),
            Evidence::Invalid,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        // Model a selection written by a different host. Re-sign the complete
        // index, so these cases reach static verification after authentication.
        let v = i as u64 + 2;
        repo.add(V1, "portable", &payload)?;
        repo.chain(v, v, v)?;
        let mut trust: Trust = serde_json::from_slice(&fs::read(root.join("trust.json"))?)?;
        for (file, kind) in [
            ("timestamp.json".to_owned(), "timestamp"),
            (format!("{v}.snapshot.json"), "snapshot"),
            (format!("{v}.targets.json"), "targets"),
        ] {
            trust.advance(Envelope::parse(&fs::read(repo.metadata(&file))?, kind)?)?;
        }
        let mut selection: Selection =
            serde_json::from_slice(&fs::read(root.join("selection.json"))?)?;
        selection.current.release = trust.cached_index(Timestamp::now())?.select(V1)?.clone();
        fs::write(root.join("selection.json"), local::encode(&selection)?)?;
        fs::write(
            version.join("receipt.json"),
            local::encode(&selection.current)?,
        )?;
        fs::write(version.join("bundle.tbnd"), &payload)?;
        let unbound = inspect(&repo.root, None, || false);
        assert_eq!(row(&unbound, ID).evidence, Evidence::Invalid);
        assert_eq!(row(&unbound, ID).version, None);
        fs::write(root.join("trust.json"), local::encode(&trust)?)?;
        let report = inspect(&repo.root, None, || false);
        assert_eq!(row(&report, ID).evidence, state, "{report:?}");
        assert_eq!(row(&report, ID).version, None);
        assert!(matches!(repo.status(), Err(Error::Archive)));
    }
    Ok(())
}
