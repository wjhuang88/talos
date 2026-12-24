use super::*;
use crate::archive::{PortableArchive, tests::tbnd};
use proptest::prelude::*;

const LINUX: Platform = PLATFORMS[0];

// Minimal image headers plus a file-backed executable segment. No executable code.
fn image((os, arch, _, _): Platform) -> Vec<u8> {
    let arm = arch == "aarch64";
    let mut data = vec![0u8; 1024];
    let fields: &[(usize, u32)] = match os {
        "linux" => &[
            (0, 0x464c457f),
            (4, 0x010102),
            (16, 2 | (if arm { 183 } else { 62 }) << 16),
            (20, 1),
            (24, 256),
            (32, 64),
            (52, 64 | 56 << 16),
            (56, 1),
            (64, 1),
            (68, 5),
            (96, 1024),
            (104, 1024),
        ],
        "macos" => &[
            (0, 0xfeedfacf),
            (4, if arm { 0x100000c } else { 0x1000007 }),
            (12, 2),
            (16, 2),
            (20, 96),
            (32, 0x19),
            (36, 72),
            (64, 1024),
            (80, 1024),
            (88, 5),
            (92, 5),
            (104, 0x80000028),
            (108, 24),
            (112, 256),
        ],
        "windows" => &[
            (0, 0x5a4d),
            (60, 128),
            (128, 0x4550),
            (132, 1 << 16 | if arm { 0xaa64 } else { 0x8664 }),
            (148, 240 | 2 << 16),
            (152, 0x20b),
            (168, 4096),
            (184, 4096),
            (188, 512),
            (208, 8192),
            (212, 512),
            (220, 3),
            (260, 16),
            (400, 512),
            (404, 4096),
            (408, 512),
            (412, 512),
            (428, 0x60000020),
        ],
        _ => unreachable!(),
    };
    for &(pos, value) in fields {
        data[pos..pos + 4].copy_from_slice(&value.to_le_bytes());
    }
    data
}

// Keep a distinct byte in each slot to catch any dependence on declaration order.
fn fixture(p: Platform) -> (String, Vec<u8>) {
    let target = p.3;
    let exe = if p.0 == "windows" { ".exe" } else { "" };
    let mut payload = std::collections::BTreeMap::new();
    let mut text = format!(
        r#"schema_version=4
[bundle]
id="native"
version="0.2.0"
host_protocol_min=1
host_protocol_max=1
target="{target}"
"#
    );
    let mut entry = |path: String, mut bytes: Vec<u8>| {
        let last = bytes.len() - 1;
        bytes[last] = payload.len() as u8;
        let declaration = format!(
            "entry=\"{path}\"\nsize={}\ndigest=\"sha256:{:x}\"\n",
            bytes.len(),
            Sha256::digest(&bytes)
        );
        payload.insert(path, bytes);
        declaration
    };
    for id in ["zeta", "beta"] {
        text.push_str(&format!(
            r#"[[components]]
id="{id}"
capability="test.{id}"
capability_version="1.0.0"
carrier="helper"
abi=1
target="{target}"
"#
        ));
        text.push_str(&entry(format!("plugins/{id}/helper{exe}"), image(p)));
        for (role, lifetime) in [("service", "session"), ("cli", "request")] {
            text.push_str(&format!(
                r#"[[components.resources]]
id="{role}"
role="{role}"
lifetime="{lifetime}"
target="{target}"
"#
            ));
            text.push_str(&entry(format!("plugins/{id}/bin/{role}{exe}"), image(p)));
        }
    }
    text.push_str("[[assets]]\n");
    text.push_str(&entry("assets/license".into(), b"license\n".to_vec()));
    (text, payload.into_values().flatten().collect())
}

#[cfg(feature = "signed-bundles")]
pub(crate) fn native_fixture(triple: &str, id: &str, version: &str) -> Vec<u8> {
    let &platform = PLATFORMS
        .iter()
        .find(|p| p.3 == triple)
        .expect("supported target");
    let (text, data) = fixture(platform);
    tbnd(
        &text
            .replace("\"native\"", &format!("\"{id}\""))
            .replace("0.2.0", version),
        &data,
    )
}

#[test]
fn all_platforms_roles_and_component_scoped_resources() {
    for &p in PLATFORMS {
        let (manifest, data) = fixture(p);
        let bytes = tbnd(&manifest, &data);
        let report = inspect(&bytes, p, &|| Ok(())).expect("valid native archive");
        assert!(report.starts_with(&format!(
            "static-only publisher=unverified native 0.2.0 {} sha256:{:x}\n",
            p.3,
            Sha256::digest(&bytes)
        )));
        assert_eq!(report.lines().count(), 8);
        for id in ["zeta", "beta"] {
            assert!(report.contains(&format!("component {id} test.{id} 1.0.0 ABI 1 ")));
            assert!(report.contains(&format!("resource {id} cli cli request ")));
            assert!(report.contains(&format!("resource {id} service service session ")));
        }
        assert!(report.contains("asset assets/license 8 sha256:"));
        assert!(PortableArchive::read(&bytes).is_err());
        for &other in PLATFORMS {
            if p.3 != other.3 {
                assert!(inspect(&bytes, other, &|| Ok(())).is_err());
            }
            if p.0 != other.0 || p.1 != other.1 {
                assert!(!executable::matches(&image(p), other));
            }
        }
    }
}

#[test]
fn windows_user_programs_exclude_firmware_and_drivers() {
    for &p in PLATFORMS.iter().filter(|p| p.0 == "windows") {
        let mut data = image(p);
        for subsystem in [0u16, 1, 2, 3, 8, 9, 10, 11, 12, 13, 16, 258] {
            data[220..222].copy_from_slice(&subsystem.to_le_bytes());
            assert_eq!(executable::matches(&data, p), matches!(subsystem, 2 | 3));
        }
    }
}

#[test]
fn malformed_headers_libraries_and_inconsistent_interpreters() {
    for &p in PLATFORMS {
        let mut data = image(p);
        for len in [0, 4, 16, 31, 63, 128, 511, 1023] {
            assert!(!executable::matches(&data[..len], p));
        }
        let (at, value) = match p.0 {
            "linux" => (16, 3), // ET_DYN with no interpreter or PIE flag
            "macos" => (12, 6), // MH_DYLIB
            _ => (151, 0x20),   // IMAGE_FILE_DLL
        };
        data[at] = value;
        assert!(!executable::matches(&data, p));
    }
    for (path, expected) in [
        ("/lib64/ld-linux-x86-64.so.2", "gnu"),
        ("/lib/ld-musl-x86_64.so.1", "musl"),
        ("/lib/ld-linux-aarch64.so.1", "neither"),
    ] {
        let mut data = image(LINUX);
        data[16] = 3;
        data[56] = 2;
        data[120] = 3;
        data[128] = 192;
        data[152] = (path.len() + 1) as u8;
        data[192..192 + path.len()].copy_from_slice(path.as_bytes());
        for p in [LINUX, PLATFORMS[2]] {
            assert_eq!(executable::matches(&data, p), p.2 == expected);
        }
    }
}

#[test]
fn closed_manifest_identity_paths_limits_and_integrity() {
    let (text, data) = fixture(LINUX);
    for (from, to) in [
        ("schema_version=4", "schema_version=3"),
        ("schema_version=4", "schema_version=4.0"),
        ("[bundle]", "extra=1\n[bundle]"),
        ("id=\"native\"", "id=\"native\"\nid=\"native\""),
        ("version=\"0.2.0\"", "version=\"0.02.0\""),
        ("host_protocol_min=1", "host_protocol_min=2"),
        ("host_protocol_max=1", "host_protocol_max=0"),
        ("[bundle]", "[bundle]\nextra=1"),
        ("[[components]]", "[[components]]\nextra=1"),
        (
            "[[components.resources]]",
            "[[components.resources]]\nextra=1",
        ),
        ("[[assets]]", "[[assets]]\nextra=1"),
        ("test.zeta", "language.rust"),
        ("test.zeta", "test.beta"),
        ("test.zeta", "test..zeta"),
        ("test.zeta", "test.con"),
        ("abi=1", "abi=0"),
        ("abi=1", "abi=\"1\""),
        ("carrier=\"helper\"", "carrier=\"wasm\""),
        ("id=\"zeta\"", "id=\"beta\""),
        ("plugins/zeta/helper", "plugins/zeta/helper.exe"),
        ("plugins/zeta/bin/service", "plugins/zeta/bin/../service"),
        ("role=\"service\"", "role=\"cli\""),
        ("lifetime=\"request\"", "lifetime=\"session\""),
        ("assets/license", "plugins/beta/helper"),
        ("assets/license", "assets/con.dat"),
        ("size=1024", "size=0"),
        ("size=1024", "size=67108865"),
        ("size=1024", "size=1023"),
        ("size=1024", "size=1024.0"),
        ("sha256:", "sha512:"),
    ] {
        let changed = text.replacen(from, to, 1);
        assert_ne!(changed, text, "{from}");
        assert!(
            inspect(&tbnd(&changed, &data), LINUX, &|| Ok(())).is_err(),
            "{to}"
        );
    }
    for (index, _) in text.match_indices(LINUX.3) {
        let mut changed = text.clone();
        changed.replace_range(index..index + LINUX.3.len(), PLATFORMS[2].3);
        assert!(inspect(&tbnd(&changed, &data), LINUX, &|| Ok(())).is_err());
    }
    for i in 0..7 {
        let mut damaged = data.clone();
        damaged[i * 1024] ^= 1;
        assert!(inspect(&tbnd(&text, &damaged), LINUX, &|| Ok(())).is_err());
    }
    let repeated = text
        .replace("id=\"cli\"", "id=\"service\"")
        .replace("/bin/cli", "/bin/service");
    assert!(inspect(&tbnd(&repeated, &data), LINUX, &|| Ok(())).is_err());
    let too_many = (0..249)
        .map(|id| {
            format!(
                "[[assets]]\nentry=\"assets/{id}\"\nsize=0\ndigest=\"sha256:{:x}\"\n",
                Sha256::digest([])
            )
        })
        .collect::<String>();
    let err =
        inspect(&tbnd(&(text + &too_many), &data), LINUX, &|| Ok(())).expect_err("256 entries");
    assert!(err.to_string().contains("255"));
}

#[test]
fn explicit_file_cancellation_suffix_and_links() -> std::io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("native.tbnd");
    let (manifest, data) = fixture(LINUX);
    let bytes = tbnd(&manifest, &data);
    fs::write(&path, &bytes)?;
    assert!(inspect_native(&path, LINUX.3, || false).is_ok());
    assert!(inspect_native(&path, "portable", || false).is_err());
    let count = std::cell::Cell::new(0);
    let error = inspect_native(&path, LINUX.3, || {
        count.set(count.get() + 1);
        count.get() >= 15
    })
    .expect_err("cancel in frame");
    assert!(matches!(error.1, Failure::Cancelled));
    let wrong = dir.path().join("bad.TBND");
    fs::write(&wrong, &bytes)?;
    assert!(inspect_native(&wrong, LINUX.3, || false).is_err());
    #[cfg(unix)]
    {
        let linked = dir.path().join("alias.tbnd");
        std::os::unix::fs::symlink(&path, &linked)?;
        assert!(inspect_native(&linked, LINUX.3, || false).is_err());
    }
    fs::File::create(&path)?.set_len(MAX_ARCHIVE_BYTES as u64 + 1)?;
    assert!(inspect_native(&path, LINUX.3, || false).is_err());
    Ok(())
}

proptest! {
    #[test]
    fn mutations_of_headers_never_panic(p in 0..PLATFORMS.len(), offset in 0..1024usize, byte in any::<u8>()) {
        let platform = PLATFORMS[p];
        let mut bytes = image(platform);
        bytes[offset] = byte;
        let _ = executable::matches(&bytes, platform);
    }
}

#[test]
fn computer_selection_is_narrower_than_static_inspection() {
    for &p in PLATFORMS {
        let expected = (p.3 != "aarch64-pc-windows-msvc").then_some(p);
        assert_eq!(computer_platform(p.0, p.1, p.2), expected);
    }
    for (os, arch, abi) in [
        ("windows", "x86_64", "gnu"),
        ("macos", "x86_64", "gnu"),
        ("linux", "aarch64", ""),
        ("macos", "arm", ""),
    ] {
        assert!(computer_platform(os, arch, abi).is_none());
    }
}

#[test]
fn pin_and_validate_exactly_one_local_computer_image() {
    let Some(platform) = build_platform() else {
        assert!(
            !cfg!(any(
                all(windows, target_arch = "x86_64", target_env = "msvc"),
                all(
                    target_os = "macos",
                    any(target_arch = "x86_64", target_arch = "aarch64")
                ),
                all(
                    target_os = "linux",
                    any(target_arch = "x86_64", target_arch = "aarch64"),
                    any(target_env = "gnu", target_env = "musl")
                )
            )),
            "a qualified build must have a Computer target"
        );
        assert!(computer_target().is_none());
        return;
    };
    assert_eq!(computer_target(), Some(platform.3));
    assert_eq!(platform.0, std::env::consts::OS);
    assert_eq!(platform.1, std::env::consts::ARCH);
    let suffix = if cfg!(windows) { ".exe" } else { "" };
    let binary = image(platform);
    let mut manifest = format!(
        r#"schema_version=4
[bundle]
id="talos-computer"
version="0.1.0"
host_protocol_min=1
host_protocol_max=1
target="{0}"
[[components]]
id="talos-computer"
capability="computer"
capability_version="1.0.0"
carrier="helper"
abi=1
target="{0}"
entry="plugins/talos-computer/helper{suffix}"
size=1024
digest="sha256:{1:x}"
"#,
        platform.3,
        Sha256::digest(&binary)
    );
    let mut contents = vec![];
    for name in ["license", "third-party-notices.txt"] {
        manifest.push_str(&format!(
            "[[assets]]\nentry=\"assets/{name}\"\nsize={}\ndigest=\"sha256:{:x}\"\n",
            name.len(),
            Sha256::digest(name)
        ));
        contents.extend(name.as_bytes());
    }
    contents.extend(&binary);
    let dir = tempfile::tempdir().expect("test fixture");
    let path = dir.path().join("local.tbnd");
    let publish = |manifest: &str| {
        let bytes = tbnd(manifest, &contents);
        std::fs::write(&path, &bytes).expect("test fixture");
        format!("{:x}", Sha256::digest(&bytes))
    };
    let hash = publish(&manifest);
    assert!(read_computer_package(&path, &hash, || true).is_err());
    assert!(read_computer_package(&path, &"0".repeat(64), || false).is_err());
    assert!(read_computer_package(&path, &hash.to_uppercase(), || false).is_err());
    #[cfg(unix)]
    {
        let link = dir.path().join("alias.tbnd");
        std::os::unix::fs::symlink(&path, &link).expect("test fixture");
        assert!(read_computer_package(&link, &hash, || false).is_err());
    }
    let selected = read_computer_package(&path, &hash, || false).expect("test fixture");
    for (a, b) in [
        ("talos-computer", "talos-computer-fixture"),
        ("\"computer\"", "\"test.computer\""),
        ("0.1.0", "0.1.1"),
        ("1.0.0", "1.0.1"),
        ("abi=1", "abi=2"),
        ("host_protocol_max=1", "host_protocol_max=2"),
        ("assets/license", "assets/other"),
        (
            "plugins/talos-computer/helper",
            "plugins/talos-computer/other",
        ),
        (
            platform.3,
            if platform == LINUX {
                "x86_64-apple-darwin"
            } else {
                LINUX.3
            },
        ),
    ] {
        let changed = publish(&manifest.replace(a, b));
        assert!(
            read_computer_package(&path, &changed, || false).is_err(),
            "{a}"
        );
    }
    assert_eq!(selected, binary);
}
