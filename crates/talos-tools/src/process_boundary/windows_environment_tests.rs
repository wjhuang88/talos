use super::encode;

#[test]
fn only_inherited_non_drive_pseudo_variables_are_skipped() {
    for name in ["=ExitCode", "=other", "=", "=1:", "=é:", "=C", "=C:extra"] {
        let key = name.encode_utf16().collect::<Vec<_>>();
        assert!(!super::should_inherit(&key), "{name}");
        assert!(encode([(key, vec![65])]).is_err(), "{name}");
    }

    for name in ["=C:", "=z:", "Path", "空"] {
        assert!(super::should_inherit(
            &name.encode_utf16().collect::<Vec<_>>()
        ));
    }
    assert!(!super::should_inherit(&[61, 0xd800]));
    assert!(super::should_inherit(&[0xd800]));
}

#[cfg(windows)]
#[tokio::test]
async fn background_block_omits_private_entries_but_keeps_drive_directories() {
    const TEST: &str = "process_boundary::windows_environment::tests::background_block_omits_private_entries_but_keeps_drive_directories";
    const HOST: &str = "TALOS_I379_BACKGROUND";
    if std::env::var_os(HOST).is_none() {
        let mut host = tokio::process::Command::new(std::env::current_exe().expect("test binary"));
        host.kill_on_drop(true)
            .args(["--exact", TEST, "--nocapture"])
            .env(HOST, "inherited")
            .env("=PrivateEntry", "fixture")
            .env("=Z:", r"Z:\work");
        let output = tokio::time::timeout(std::time::Duration::from_secs(30), host.output())
            .await
            .expect("isolated host timed out")
            .expect("run isolated host");
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("background-block-verified"));
        return;
    }

    let extra = std::collections::BTreeMap::from([(HOST.to_owned(), "overridden".to_owned())]);
    let block = super::super::windows_environment(&extra).expect("background environment");
    let block = String::from_utf16_lossy(&block);
    assert!(
        !block
            .split('\0')
            .any(|entry| entry.starts_with("=PrivateEntry="))
    );
    assert!(block.split('\0').any(|entry| entry == r"=Z:=Z:\work"));
    assert!(
        block
            .split('\0')
            .any(|entry| entry == "TALOS_I379_BACKGROUND=overridden")
    );
    assert!(std::env::vars_os().any(|(name, val)| name == "=PrivateEntry" && val == "fixture"));
    println!("background-block-verified");
}

#[test]
fn filtering_leaves_invalid_ordinary_entries_for_strict_validation() {
    for key in [vec![], vec![65, 61, 66], vec![65, 0]] {
        assert!(super::should_inherit(&key));
        assert!(encode([(key, vec![])]).is_err());
    }
}

#[test]
fn empty_and_nonempty_blocks_have_double_nul_terminators() {
    let private =
        ["=ExitCode", "=another"].map(|key| (key.encode_utf16().collect::<Vec<_>>(), vec![65]));
    let filtered = private
        .into_iter()
        .filter(|(name, _)| super::should_inherit(name));
    assert_eq!(encode(filtered).expect("only private entries"), vec![0, 0]);
    assert_eq!(encode([]).expect("empty"), vec![0, 0]);
    assert_eq!(
        encode([(vec![65], vec![])]).expect("empty value"),
        vec![65, 61, 0, 0]
    );
}

#[test]
fn preserves_raw_utf16_and_drive_current_directory() {
    assert_eq!(
        encode([(vec![65], vec![0xd800, 0xdc00, 0xdfff])]).expect("raw units"),
        vec![65, 61, 0xd800, 0xdc00, 0xdfff, 0, 0]
    );
    assert!(encode([(vec![61, 67, 58], vec![67, 58, 92])]).is_ok());
}

#[test]
fn invalid_entries_fail_without_returning_a_partial_block() {
    for name in [vec![], vec![0], vec![65, 61], vec![61], vec![61, 49, 58]] {
        assert!(encode([(name, vec![66])]).is_err());
    }
    assert!(encode([(vec![65], vec![66, 0, 67])]).is_err());
}

#[cfg(windows)]
#[test]
fn explicit_snapshot_overrides_case_equivalent_keys_and_preserves_nonunicode() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    let block = super::snapshot([
        (OsString::from("Path"), OsString::from("old")),
        (OsString::from("PATH"), OsString::from_wide(&[0xd800])),
    ])
    .expect("explicit environment");
    let entries = block
        .split(|unit| *unit == 0)
        .filter(|entry| !entry.is_empty())
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].last(), Some(&0xd800));
    assert!(super::snapshot([(OsString::new(), OsString::from("invalid"))]).is_err());
    assert!(super::snapshot([(OsString::from("a=b"), OsString::from("invalid"))]).is_err());
}
