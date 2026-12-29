//! The language report is a property of the binary, independent of the caller's files.
use std::{fs, net::TcpListener, path::Path, process::Command};

use serde_json::{Value, json};
use talos_text::KNOWN_LANGUAGES;

fn report(home: &Path, project: &Path, extra: &[&str], json: bool) -> anyhow::Result<String> {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_talos"));
    cmd.current_dir(project)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("XDG_CONFIG_HOME", home)
        .env("RUST_LOG", "off,talos_plugin::language=trace")
        .args(extra)
        .args(["diagnostics", "languages"]);
    if json {
        cmd.arg("--json");
    }
    let output = cmd.output()?;
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{output:?}"
    );
    Ok(String::from_utf8(output.stdout)?)
}

#[test]
fn text_and_json_agree_on_build_capabilities() -> anyhow::Result<()> {
    let home = tempfile::tempdir()?;
    let project = tempfile::tempdir()?;
    let run = |json| report(home.path(), project.path(), &[], json);
    let text = run(false)?;
    let json = run(true)?;
    assert_eq!(run(false)?, text);
    assert_eq!(run(true)?, json);
    assert_eq!(fs::read_dir(home.path())?.count(), 0);
    assert_eq!(fs::read_dir(project.path())?.count(), 0);

    let report: Value = serde_json::from_str(&json)?;
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["scope"], "build");
    assert_eq!(report["operation_semantics"], "attempt_only");
    let rows = report["languages"].as_array().expect("inventory");
    let mut lines = text.lines().filter(|line| line.starts_with("language."));
    assert_eq!(rows.len(), KNOWN_LANGUAGES.len());
    assert!(text.contains("this build"));
    for (row, info) in rows.iter().zip(KNOWN_LANGUAGES) {
        let download = matches!(
            info.id,
            "rust"
                | "python"
                | "go"
                | "c"
                | "cpp"
                | "java"
                | "kotlin"
                | "c-sharp"
                | "dart"
                | "swift"
                | "bash"
                | "powershell"
                | "lua"
                | "php"
                | "ruby"
                | "json"
                | "toml"
                | "sql"
                | "html"
                | "css"
                | "markdown"
                | "javascript"
                | "typescript"
        )
        .then(|| format!("talos-language-{}", info.id));
        let builtin = info.builtin_support();
        let capability = format!("language.{}", info.id);
        assert_eq!(
            row,
            &json!({
                "id": info.id, "capability": capability, "extensions": info.extensions,
                "aliases": info.aliases, "grammar_available": builtin.grammar_available,
                "builtin_operations": builtin.operations, "download_id": download,
            })
        );
        let aliases = info.aliases.join(",");
        assert_eq!(
            lines
                .next()
                .expect("row")
                .split_whitespace()
                .collect::<Vec<_>>(),
            [
                capability.as_str(),
                &info.extensions.join(","),
                if aliases.is_empty() { "-" } else { &aliases },
                if builtin.grammar_available {
                    "yes"
                } else {
                    "no"
                },
                download.as_deref().unwrap_or("-"),
            ]
        );
        if builtin.grammar_available {
            assert!(text.contains(&builtin.operations.join(", ")));
        } else {
            assert!(builtin.operations.is_empty());
        }
    }
    assert!(lines.next().is_none());
    Ok(())
}

#[test]
fn diagnostics_ignore_config_workspace_store_and_explicit_plugins() -> anyhow::Result<()> {
    let home = tempfile::tempdir()?;
    let project = tempfile::tempdir()?;
    let run = |extra: &[&str]| -> anyhow::Result<_> {
        Ok([
            report(home.path(), project.path(), extra, false)?,
            report(home.path(), project.path(), extra, true)?,
        ])
    };
    let baseline = run(&[])?;
    let store = home.path().join(".talos/bundles");
    fs::create_dir_all(&store)?;
    let config = home.path().join(".talos/config.toml");
    let source = project.path().join("private.rs");
    let policy = store.join("discovery.json");
    fs::write(&source, "fn private_source() {}")?;
    fs::write(&policy, "private invalid store")?;
    fs::write(&config, "invalid = [")?;
    assert_eq!(run(&["--plugin", "missing"])?, baseline);

    let model = TcpListener::bind("127.0.0.1:0")?;
    model.set_nonblocking(true)?;
    let settings = format!(
        "provider = 'openai'\nmodel = 'gpt-4o'\n[providers.openai]\nbase_url = 'http://{}/v1'\n",
        model.local_addr()?
    );
    fs::write(&config, &settings)?;
    assert_eq!(run(&[])?, baseline);
    assert_eq!(
        model.accept().expect_err("no request").kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(fs::read_to_string(config)?, settings);
    assert_eq!(fs::read_to_string(source)?, "fn private_source() {}");
    assert_eq!(fs::read_to_string(policy)?, "private invalid store");
    assert_eq!(fs::read_dir(home.path().join(".talos"))?.count(), 2);
    assert_eq!(fs::read_dir(store)?.count(), 1);
    assert_eq!(fs::read_dir(project.path())?.count(), 1);
    Ok(())
}
