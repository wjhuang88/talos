//! Only an explicitly selected local terminal can start Browser setup.
use std::process::{Command, Stdio};

#[test]
fn browser_never_inherits_provider_options_or_pipe_approval() {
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
            .env("RUST_BACKTRACE", "1")
            .current_dir(root.path())
            .args(&options)
            .args([
                "browser",
                "session",
                "--bundle",
                "/private-marker.tbnd",
                "--sha256",
                "invalid",
                "--chromium",
                "/private-marker",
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
        assert!(!message.contains("backtrace"), "{message}");
        assert!(!message.contains("private-marker"));
        assert!(result.stdout.is_empty());
    }
    assert!(!root.path().join(".talos").exists());
}

#[test]
fn help_names_the_local_inputs_and_no_automatic_entry_points() {
    let output = Command::new(env!("CARGO_BIN_EXE_talos"))
        .args(["browser", "session", "--help"])
        .output()
        .expect("help");
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).expect("UTF-8");
    for flag in ["--sha256", "--bundle", "--chromium", "Linux x86_64"] {
        assert!(help.contains(flag));
    }
    for flag in ["--agent", "--url", "--profile", "--auto"] {
        assert!(!help.contains(flag));
    }
}

#[test]
fn browser_is_still_an_ordinary_print_prompt() {
    for args in [
        ["--mock", "-p", "browser"],
        ["browser", "--mock", "-p"],
        ["--mock", "browser", "--print"],
    ] {
        let root = tempfile::tempdir().expect("home");
        let result = Command::new(env!("CARGO_BIN_EXE_talos"))
            .env("HOME", root.path())
            .env("USERPROFILE", root.path())
            .current_dir(root.path())
            .args(args)
            .stdin(Stdio::null())
            .output()
            .expect("run");
        assert!(
            result.status.success(),
            "{args:?} {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(String::from_utf8_lossy(&result.stdout).contains("mock LLM"));
    }
}
