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
