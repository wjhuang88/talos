//! The operator command is independent of model and workspace setup.
use std::process::Command;

#[test]
fn help_and_invalid_download_do_not_bootstrap_or_echo_the_source() {
    let tmp = tempfile::tempdir().expect("private home");
    let home = tmp.path();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_talos"))
            .args(args)
            .current_dir(home)
            .env("HOME", home)
            .env("USERPROFILE", home)
            .env("XDG_CONFIG_HOME", home)
            .env("HTTPS_PROXY", "http://127.0.0.1:1")
            .output()
            .expect("run talos")
    };
    for args in [
        &["--help"][..],
        &["--version"],
        &["bundle", "--help"],
        &["bundle", "download", "--help"],
    ] {
        let result = run(args);
        assert!(result.status.success());
        if args.contains(&"download") {
            let help = String::from_utf8_lossy(&result.stdout);
            assert!(
                help.contains("--approve")
                    && help.contains("--source")
                    && help.contains("--root-sha256")
            );
        }
    }
    for lang in ["rust", "python"] {
        for source in [
            "https://user:do-not-echo@plugins.example.org/",
            "https://127.0.0.1/",
            "https://plugins.example.org/?key=do-not-echo",
        ] {
            let result = run(&[
                "bundle",
                "download",
                lang,
                "--source",
                source,
                "--version",
                "0.3.0",
                "--root-sha256",
                &"0".repeat(64),
            ]);
            assert!(!result.status.success());
            assert!(result.stdout.is_empty());
            let diagnostic = String::from_utf8_lossy(&result.stderr);
            assert!(diagnostic.contains("public HTTPS repository"));
            assert!(!diagnostic.contains("do-not-echo"));
        }
    }
    for name in [
        "other",
        "rs",
        "py",
        ".py",
        "Rust",
        " python ",
        "talos-language-rust",
    ] {
        let rejected = run(&[
            "bundle",
            "download",
            name,
            "--source",
            "https://plugins.example.org/",
            "--version",
            "0.3.0",
            "--root-sha256",
            &"0".repeat(64),
        ]);
        assert_eq!(rejected.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&rejected.stderr).contains("choose rust or python"));
    }
    assert!(!home.join(".talos").exists());
}
