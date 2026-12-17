//! A deliberately small ELF header and one file-backed executable segment.
//! The bytes are data only. The Kit must not try to execute them.
use sha2::{Digest, Sha256};
use std::{fs, process::Command};

const TARGET: &str = "x86_64-unknown-linux-gnu";

#[test]
fn native_report_is_static_and_portable_commands_still_refuse_it() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let mut elf = [0u8; 128];
    elf[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
    for (at, value) in [
        (16, 2),
        (18, 62),
        (20, 1),
        (24, 120),
        (32, 64),
        (52, 64),
        (54, 56),
        (56, 1),
        (64, 1),
        (68, 5),
        (96, 128),
        (104, 128),
    ] {
        elf[at] = value;
    }
    let digest = format!("sha256:{:x}", Sha256::digest(elf));
    let manifest = format!(
        r#"schema_version=4
[bundle]
id="demo"
version="1.0.0"
host_protocol_min=1
host_protocol_max=1
target="{TARGET}"
[[components]]
id="probe"
capability="demo.probe"
capability_version="2.0.0"
carrier="helper"
abi=1
target="{TARGET}"
entry="plugins/probe/helper"
size=128
digest="{digest}"
"#
    );
    // A single raw Zstandard block with the explicit content size.
    let frame = [0x28, 0xb5, 0x2f, 0xfd, 0x20, 128, 1, 4, 0];
    let mut bytes = b"TBND".to_vec();
    for n in [1, manifest.len() as u32, (frame.len() + elf.len()) as u32] {
        bytes.extend(n.to_le_bytes());
    }
    bytes.extend(manifest.as_bytes());
    bytes.extend(frame);
    bytes.extend(elf);
    let archive = root.join("demo.tbnd");
    fs::write(&archive, &bytes)?;
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_talos-plugin-testkit"))
            .current_dir(root)
            .env("PATH", "")
            .args(args)
            .arg(&archive)
            .output()
    };
    let inspect = ["inspect-native", "--target", TARGET];
    let out = run(&inspect)?;
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty());
    assert_eq!(
        String::from_utf8(out.stdout)?,
        format!(
            "static-only publisher=unverified demo 1.0.0 {TARGET} sha256:{:x}\ncomponent probe demo.probe 2.0.0 ABI 1 plugins/probe/helper 128 {digest}\n",
            Sha256::digest(&bytes)
        )
    );
    for args in [
        &["validate"][..],
        &["test"],
        &["verify"],
        &["inspect-native"],
        &["inspect-native", "--target", "x86_64-unknown-linux-musl"],
    ] {
        let out = run(args)?;
        assert!(!out.status.success() && out.stdout.is_empty());
    }
    assert_eq!(fs::read_dir(root)?.count(), 1);
    assert_eq!(fs::read(&archive)?, bytes);
    fs::write(&archive, &bytes[..bytes.len() - 1])?;
    let rejected = run(&inspect)?;
    assert!(!rejected.status.success() && rejected.stdout.is_empty());
    Ok(())
}
