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
        &["bundle", "add", "--help"],
        &["bundle", "download", "--help"],
    ] {
        let result = run(args);
        assert!(result.status.success());
        if args.contains(&"add") {
            let help = String::from_utf8_lossy(&result.stdout);
            assert!(help.contains("--from-file") && help.contains("0.3.0"));
        }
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
        "go",
        "javascript",
        "typescript",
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
    for name in [
        "rs",
        "py",
        ".py",
        "Rust",
        " python ",
        "talos-language-rust",
        "golang",
        ".go",
        "Go",
        "go ",
        "talos-language-go",
        "cc",
        "C",
        "c++",
        "c#",
        "cs",
        "kts",
        "Java",
        "talos-language-swift",
        "sh",
        "zsh",
        "ps1",
        "PowerShell",
        "PHP",
        "rb",
        "JSON",
        ".toml",
        "SQL",
        "htm",
        "CSS",
        "md",
        "talos-language-markdown",
        "js",
        "jsx",
        "mjs",
        "JavaScript",
        "ts",
        "tsx",
        "TypeScript",
        "talos-language-typescript",
    ] {
        for action in ["add", "remove"] {
            let rejected = run(&["bundle", action, name]);
            assert_eq!(rejected.status.code(), Some(2));
        }
    }
    for &name in DIRECT_RELEASES {
        assert_eq!(run(&["bundle", "session", name]).status.code(), Some(2));
    }
    assert!(!home.join(".talos").exists());
}

const DIRECT_RELEASES: &[&str] = &[
    "go",
    "c",
    "cpp",
    "java",
    "kotlin",
    "c-sharp",
    "dart",
    "swift",
    "bash",
    "powershell",
    "lua",
    "php",
    "ruby",
    "json",
    "toml",
    "sql",
    "html",
    "css",
    "markdown",
    "javascript",
    "typescript",
];

#[test]
fn direct_release_does_not_expand_the_signed_selector() {
    use talos_plugin::signed::download::{DirectLanguage, Language};

    // Keep this match exhaustive for downstream signed clients.
    for signed in [Language::Rust, Language::Python] {
        let name = match signed {
            Language::Rust => "rust",
            Language::Python => "python",
        };
        let direct = DirectLanguage::from_name(name).expect("release");
        assert_eq!(direct.id(), signed.id());
        assert_eq!(direct.version(), "0.3.2");
    }
    assert_eq!(DirectLanguage::ALL.len(), DIRECT_RELEASES.len() + 2);
    for &name in DIRECT_RELEASES {
        assert_eq!(Language::from_name(name), None);
        let direct = DirectLanguage::from_name(name).expect("release");
        assert_eq!(direct.version(), "0.1.0");
    }
    for &direct in DirectLanguage::ALL {
        let name = direct.name();
        assert_eq!(direct.id(), format!("talos-language-{name}"));
        let (file, length) = direct.asset();
        let (sha, filename) = file.split_once('.').expect("archive pin");
        assert_eq!(
            filename,
            format!("{}-{}-portable.tbnd", direct.id(), direct.version())
        );
        assert!(direct.pinned_version(&vec![0; length]).is_none());
        let (module, size) = direct.module_pin().expect("module pin");
        for pin in [sha, module.strip_prefix("sha256:").expect("digest")] {
            assert_eq!(pin.len(), 64);
            assert!(
                pin.bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            );
        }
        assert!(length > 0 && size > 0);
    }
}
