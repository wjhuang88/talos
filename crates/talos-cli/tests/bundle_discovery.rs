//! Process boundary between explicit diagnostics and ordinary CLI startup.
use std::{fs, path::Path, process::Command};

fn talos(home: &Path, project: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_talos"));
    cmd.current_dir(project)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("XDG_CONFIG_HOME", home)
        .env("HTTPS_PROXY", "http://127.0.0.1:1");
    cmd
}

#[test]
fn uninstall_requires_an_existing_managed_selection_before_model_setup() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let home = tmp.path();
    let project = home.join("project");
    fs::create_dir_all(project.join(".talos/bundles"))?;
    fs::create_dir(home.join(".talos"))?;
    fs::write(home.join(".talos/config.toml"), b"invalid = [")?;
    let store = home.join("private");
    let help = talos(home, &project)
        .args(["bundle", "uninstall", "--help"])
        .output()?;
    assert!(help.status.success());
    assert!(String::from_utf8(help.stdout)?.contains("--approve"));
    for approval in [None, Some("not-consent")] {
        let mut cmd = talos(home, &project);
        cmd.args(["bundle", "uninstall", "talos-language-rust", "--root"])
            .arg(&store);
        if let Some(token) = approval {
            cmd.args(["--approve", token]);
        }
        let out = cmd.output()?;
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        let message = String::from_utf8(out.stderr)?;
        assert!(!message.contains("config.toml") && !message.contains("not-consent"));
        assert!(!store.exists() && !home.join(".talos/bundles").exists());
        assert_eq!(fs::read_dir(project.join(".talos/bundles"))?.count(), 0);
    }
    Ok(())
}

#[test]
fn private_root_missing_then_policy_only_is_read_only_and_redacted() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let home = tmp.path().canonicalize()?;
    let project = home.join("project");
    let decoy = project.join(".talos/bundles");
    fs::create_dir_all(&decoy)?;
    fs::write(decoy.join("discovery.json"), b"decoy")?;
    let store = home.join(".talos/bundles");
    let list = || -> anyhow::Result<serde_json::Value> {
        let output = talos(&home, &project)
            .args(["bundle", "list", "--root"])
            .arg(&store)
            .output()?;
        assert!(output.status.success() && output.stderr.is_empty());
        let text = String::from_utf8(output.stdout)?;
        assert!(!text.contains("private-origin") && !text.contains("decoy"));
        Ok(serde_json::from_str(&text)?)
    };
    let clean = list()?;
    assert_eq!(clean["managed_only"], true);
    assert_eq!(clean["issues"], serde_json::json!([]));
    assert_eq!(clean["rows"][0]["evidence"], "missing");
    assert!(!store.exists());
    #[cfg(unix)]
    {
        let output = talos(&home, &project).args(["bundle", "list"]).output()?;
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&output.stdout)?,
            clean
        );
        assert!(!home.join(".talos").exists());
    }
    fs::create_dir_all(&store)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&store, fs::Permissions::from_mode(0o700))?;
    }
    let file = store.join("discovery.json");
    let policy = br#"{"schema_version":1,"exclusions":{"talos-language-rust":"removed"}}"#;
    fs::write(&file, policy)?;
    let report = list()?;
    assert_eq!(report["rows"][1]["exclusion"], "removed");
    assert_eq!(report, list()?);
    assert_eq!(fs::read(&file)?, policy);
    fs::write(file, b"private-origin")?;
    assert_eq!(list()?["issues"], serde_json::json!(["policy"]));
    assert_eq!(fs::read_dir(&store)?.count(), 1);
    for args in [
        &["--help"][..],
        &["--version"],
        &["bundle", "list", "--help"],
    ] {
        let output = talos(&home, &project).args(args).output()?;
        assert!(output.status.success());
        assert!(!String::from_utf8_lossy(&output.stdout).contains("managed_only"));
    }
    Ok(())
}

#[test]
fn policy_changes_require_a_preview_and_only_edit_the_managed_root() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let home = tmp.path().canonicalize()?;
    let project = home.join("project");
    let decoy = project.join(".talos/bundles");
    fs::create_dir_all(&decoy)?;
    let decoy_file = decoy.join("discovery.json");
    fs::write(&decoy_file, b"project choices")?;
    fs::create_dir(home.join(".talos"))?;
    fs::write(home.join(".talos/config.toml"), b"invalid = [")?;
    let store = home.join(".talos/bundles");
    let policy = store.join("discovery.json");
    let id = "talos-language-rust";
    let run = |choice: &str, approval: Option<&str>| {
        let mut cli = talos(&home, &project);
        cli.args([
            "--plugin",
            "nonexistent",
            "bundle",
            "policy",
            id,
            choice,
            "--root",
        ])
        .arg(&store);
        if let Some(token) = approval {
            cli.args(["--approve", token]);
        }
        cli.output()
    };
    for invalid in ["enable", "uninstall", "Disabled"] {
        assert_eq!(run(invalid, None)?.status.code(), Some(2));
    }
    for (choice, expected) in [
        ("disabled", Some("disabled")),
        ("removed", Some("removed")),
        ("clear", None),
    ] {
        let before = fs::read(&policy).ok();
        let pending = run(choice, None)?;
        assert!(pending.status.success(), "{pending:?}");
        assert_eq!(pending.stdout, run(choice, None)?.stdout);
        let value: serde_json::Value = serde_json::from_slice(&pending.stdout)?;
        assert_eq!(value["preview"]["destination"], serde_json::json!(store));
        assert_eq!(value["preview"]["bundle_id"], id);
        assert_eq!(
            value["preview"]["requested_exclusion"],
            serde_json::json!(expected)
        );
        assert_eq!(value["preview"]["will_write"], true);
        let revision = &value["preview"]["revision"];
        assert_eq!(revision["schema_version"], 2);
        assert_eq!(
            revision["before"],
            match choice {
                "disabled" => 0,
                "removed" => 1,
                _ => 2,
            }
        );
        assert_eq!(
            revision["after"],
            match choice {
                "disabled" => 1,
                "removed" => 2,
                _ => 3,
            }
        );
        assert_eq!(
            revision.get("migration_warning").is_some(),
            before.is_none()
        );
        let token = value["approval_sha256"].as_str().expect("digest");
        assert_eq!(token.len(), 64);
        assert_eq!(run(choice, Some(&"0".repeat(64)))?.status.code(), Some(1));
        assert_eq!(fs::read(&policy).ok(), before);
        if before.is_none() {
            assert!(!store.exists());
        }
        let applied = run(choice, Some(token))?;
        assert!(applied.status.success(), "{applied:?}");
        assert_eq!(run(choice, Some(token))?.status.code(), Some(1));
        let list = talos(&home, &project)
            .args(["bundle", "list", "--root"])
            .arg(&store)
            .output()?;
        let report: serde_json::Value = serde_json::from_slice(&list.stdout)?;
        assert_eq!(report["issues"], serde_json::json!([]));
        assert_eq!(report["rows"][1]["bundle_id"], id);
        assert_eq!(report["rows"][1]["exclusion"], serde_json::json!(expected));
        assert_eq!(report["rows"][1]["evidence"], "missing");
        assert_eq!(fs::read_dir(&store)?.count(), 1);
        assert_eq!(fs::read(&decoy_file)?, b"project choices");
    }
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&fs::read(policy)?)?,
        serde_json::json!({"schema_version":2,"exclusions":{},"revisions":{"talos-language-rust":3,"talos-language-python":0}})
    );
    Ok(())
}

#[test]
fn session_preview_needs_no_config_and_choices_are_invocation_only() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let project = home.join("project");
    fs::create_dir(&project)?;
    let config = home.join(".talos");
    fs::create_dir(&config)?;
    fs::write(config.join("config.toml"), b"invalid = [")?;
    let preview = talos(&home, &project)
        .args(["--plugin", "missing", "bundle", "session", "rust"])
        .output()?;
    assert_eq!(preview.status.code(), Some(1));
    assert!(preview.stdout.is_empty());
    assert!(String::from_utf8_lossy(&preview.stderr).contains("language unavailable"));
    let choice = format!("rust={}", "0".repeat(64));
    for more in [
        vec!["--repl"],
        vec!["bundle", "list"],
        vec!["--use-language", &choice],
    ] {
        let out = talos(&home, &project)
            .args(["--use-language", &choice])
            .args(more)
            .output()?;
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&out.stderr).contains(&choice));
    }
    assert_eq!(fs::read_dir(&config)?.count(), 1);
    assert_eq!(fs::read_dir(&project)?.count(), 0);
    Ok(())
}

#[test]
fn native_inspection_rejects_bad_input_before_model_or_store_setup() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let home = tmp.path();
    fs::create_dir(home.join(".talos"))?;
    fs::write(home.join(".talos/config.toml"), b"invalid = [")?;
    let file = home.join("native.tbnd");
    fs::write(&file, b"truncated")?;
    let output = talos(home, home)
        .args([
            "bundle",
            "inspect-native",
            "--target",
            "x86_64-unknown-linux-gnu",
        ])
        .arg(&file)
        .env("PATH", "")
        .output()?;
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr)?.contains("missing TBND header"));
    assert_eq!(fs::read_dir(home.join(".talos"))?.count(), 1);
    assert_eq!(fs::read(&file)?, b"truncated");
    Ok(())
}

#[test]
fn helper_recording_checks_are_offline_and_do_not_echo_private_data() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let home = tmp.path();
    fs::create_dir(home.join(".talos"))?;
    fs::write(home.join(".talos/config.toml"), b"invalid = [")?;
    let input = home.join("private.bin");
    let run = || {
        talos(home, home)
            .args(["bundle", "check-protocol", "--capability", "test.computer"])
            .env("RUST_LIB_BACKTRACE", "1")
            .arg(&input)
            .env("PATH", "")
            .output()
    };
    let mut bytes = Vec::new();
    let session = "0123456789abcdef0123456789abcdef";
    let greeting = |kind| {
        serde_json::json!({"session": session, "type": kind, "major": 1,
        "minor": 0, "capability": "test.computer", "max_frame": 1024})
    };
    for body in [
        greeting("hello"),
        greeting("ready"),
        serde_json::json!({"session": session, "type":"request", "id":1, "timeout_ms":20, "payload":"private"}),
        serde_json::json!({"session": session, "type":"result", "id":1, "payload":"private"}),
        serde_json::json!({"session": session, "type":"stop"}),
        serde_json::json!({"session": session, "type":"stopped"}),
    ] {
        let data = serde_json::to_vec(&body)?;
        bytes.extend(u32::try_from(data.len())?.to_be_bytes());
        bytes.extend(data);
        if body["type"] == "request" {
            fs::write(&input, &bytes)?;
            let failed = run()?;
            assert_eq!(failed.status.code(), Some(1));
            assert!(failed.stdout.is_empty());
            let diagnostic = String::from_utf8(failed.stderr)?;
            assert_eq!(diagnostic.trim(), "Error: helper reply indeterminate");
        }
    }
    fs::write(&input, &bytes)?;
    let checked = run()?;
    assert!(checked.status.success(), "{checked:?}");
    assert_eq!(
        String::from_utf8(checked.stdout)?,
        "offline-only protocol=1.0 requests=1 results=1 errors=0\n"
    );
    assert_eq!(fs::read_dir(home.join(".talos"))?.count(), 1);
    assert_eq!(fs::read(input)?, bytes);
    Ok(())
}
