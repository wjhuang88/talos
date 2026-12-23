//! No setup, implicit selection or automatic approvals in default CLI modes.
use std::process::{Command, Stdio};

#[test]
fn no_implicit_provider_or_noninteractive_approval() {
    let root = tempfile::tempdir().expect("home");
    for options in [
        vec!["--mock"],
        vec!["--provider", "fixture"],
        vec!["--model", "other"],
        vec!["--print"],
        vec![],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_talos"))
            .env("HOME", root.path())
            .env("USERPROFILE", root.path())
            .current_dir(root.path())
            .args(&options)
            .args([
                "computer",
                "session",
                "--agent",
                "--bundle",
                "not-a-bundle.tbnd",
                "--sha256",
                "invalid",
                "--pid",
                "1",
            ])
            .stdin(Stdio::null())
            .output()
            .expect("run");
        assert!(!result.status.success());
        let message = String::from_utf8_lossy(&result.stderr);
        if options.is_empty() {
            assert!(
                message.contains("interactive terminal") || message.contains("require Linux"),
                "{message}"
            );
        } else {
            assert!(message.contains("reject top-level options"), "{message}");
        }
    }
    let result = Command::new(env!("CARGO_BIN_EXE_talos"))
        .env("HOME", root.path())
        .env("USERPROFILE", root.path())
        .current_dir(root.path())
        .args(["computer", "recover"])
        .stdin(Stdio::null())
        .output()
        .expect("run");
    assert!(!result.status.success());
    assert!(!root.path().join(".talos/computer").exists());
}
