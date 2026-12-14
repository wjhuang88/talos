//! Exercise admission at each script entry point before any output is sent.
use std::{fs, process::Stdio, time::Duration};
use tokio::{io::AsyncWriteExt, process::Command};

#[tokio::test]
async fn duplicate_language_stops_each_cli_mode_before_publication() {
    let home = tempfile::tempdir().expect("isolated home");
    for name in ["first", "second"] {
        let dir = home.path().join(name);
        fs::create_dir(&dir).expect("package");
        fs::write(
            dir.join("talos-plugin.toml"),
            format!(
                r#"[plugin]
name = "{name}"
version = "1.0.0"
carrier = "wasm"
artifact = "provider.wat"
[language_provider]
language = "rust"
artifact = "provider.wat"
"#
            ),
        )
        .expect("manifest");
        fs::write(
            dir.join("provider.wat"),
            r#"(module
                (memory (export "memory") 1)
                (func (export "talos_language_abi_version") (result i32) i32.const 1)
                (func (export "talos_language_run") (param i32 i32) (result i64) unreachable))"#,
        )
        .expect("guest");
    }

    for args in [
        &["--print", "inspect"][..],
        &[],
        &["--inline"],
        &["--mode", "rpc"],
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_talos"))
            .current_dir(home.path())
            .env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .env("XDG_CONFIG_HOME", home.path())
            .args([
                "--mock",
                "--no-context",
                "--plugin",
                "second",
                "--plugin",
                "first",
            ])
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .expect("start CLI");
        if args.is_empty() {
            child
                .stdin
                .take()
                .expect("pipe")
                .write_all(b"inspect\n")
                .await
                .expect("prompt");
        }
        let output = tokio::time::timeout(Duration::from_secs(20), child.wait_with_output())
            .await
            .expect("bounded CLI")
            .expect("CLI result");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.code() == Some(1)
                && output.stdout.is_empty()
                && error.contains(r#"duplicate explicit language "rust" in "first" and "second""#),
            "{args:?}: {output:?}"
        );
    }
}
