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
                message.contains("interactive terminal")
                    || message.contains("unavailable on this platform"),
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

#[test]
fn computer_diagnostics_and_help_announce_only_matching_entry_points() {
    let root = tempfile::tempdir().expect("home");
    let run = |args: &[&str]| {
        let result = Command::new(env!("CARGO_BIN_EXE_talos"))
            .env("HOME", root.path())
            .env("USERPROFILE", root.path())
            .current_dir(root.path())
            .args(args)
            .stdin(Stdio::null())
            .output()
            .expect("run");
        assert!(result.status.success(), "{:?}", result.stderr);
        String::from_utf8(result.stdout).expect("text")
    };
    let message = run(&["diagnostics", "computer"]);
    assert!(message.contains("unavailable"));
    assert!(message.contains("ComputerTasks"));
    let target = talos_plugin::archive::computer_target();
    if let Some(target) = target {
        assert!(message.contains(target) && message.contains("/computer enable SHA256 PATH"));
        assert!(message.contains("/computer setup SHA256 PATH"));
    } else {
        assert!(message.contains("does not support"));
    }
    assert_eq!(
        message.contains("/computer actions SHA256 PATH"),
        target.is_some()
    );
    if cfg!(unix) && target.is_some() {
        assert!(
            message.contains("semantic controls only")
                && message.contains("No screenshots or gestures.")
        );
        assert_eq!(
            message.contains("static musl build"),
            cfg!(target_os = "linux")
        );
        assert!(!message.contains("Capture and sharing"));
    }
    assert_eq!(
        message.contains("AT-SPI download"),
        matches!(
            target,
            Some(
                "x86_64-unknown-linux-gnu"
                    | "x86_64-unknown-linux-musl"
                    | "aarch64-unknown-linux-musl"
            )
        )
    );
    let help = run(&["computer", "session", "--help"]);
    for flag in ["--bundle", "--pid", "--sha256", "--agent"] {
        assert!(help.contains(flag));
    }
    assert!(!root.path().join(".talos/computer").exists());
}
