use super::{Asset, PortableArchive, container, valid_id, valid_version};
use proptest::prelude::*;
use sha2::{Digest, Sha256};

fn envelope(manifest: &[u8], frame: &[u8]) -> Vec<u8> {
    let mut wire = b"TBND".to_vec();
    for n in [1, manifest.len() as u32, frame.len() as u32] {
        wire.extend_from_slice(&n.to_le_bytes());
    }
    wire.extend_from_slice(manifest);
    wire.extend_from_slice(frame);
    wire
}

// A standard frame with a 128 KiB window and one raw block (RFC 8878).
fn raw(data: &[u8], declared: u32) -> Vec<u8> {
    assert!(data.len() <= 128 * 1024);
    let mut frame = vec![0x28, 0xb5, 0x2f, 0xfd, 0x80, 56];
    frame.extend_from_slice(&declared.to_le_bytes());
    frame.extend_from_slice(&((data.len() as u32) << 3 | 1).to_le_bytes()[..3]);
    frame.extend_from_slice(data);
    frame
}

pub(crate) fn tbnd(manifest: &str, data: &[u8]) -> Vec<u8> {
    envelope(manifest.as_bytes(), &raw(data, data.len() as u32))
}

fn manifest(data: &[u8]) -> String {
    format!(
        r#"schema_version = 3
[bundle]
id = "languages"
version = "0.2.0"
host_protocol_min = 1
host_protocol_max = 1
[[components]]
id = "rust"
capability = "language.rust"
capability_version = "1.0.0"
carrier = "wasm"
abi = 2
target = "portable"
entry = "plugins/rust/provider.wasm"
size = {}
digest = "sha256:{:x}"
"#,
        data.len(),
        Sha256::digest(data)
    )
}

fn asset(name: &str, size: usize) -> Asset {
    Asset {
        entry: name.into(),
        size,
        digest: format!("sha256:{:x}", Sha256::digest([])),
    }
}

#[test]
fn reject_path_aliases_special_names_and_nested_authorities() {
    for name in [
        "",
        "/outside",
        "c:/root",
        "a\\b",
        "../parent",
        "a/./b",
        ".hidden",
        "a/../b",
        "assets//file",
        "assets/file/",
        "a./b",
        "CON",
        "con.txt",
        "lpt9",
        "aux",
        "nul",
        "com1.js",
        "prn",
        "x y",
        "a:b",
        "x\0y",
        "assets/é",
        "assets/Upper",
    ] {
        assert!(!container::safe_path(name), "accepted {name:?}");
    }
    assert!(container::safe_path(&"x".repeat(240)));
    assert!(!container::safe_path(&"x".repeat(241)));
    let mut m = super::parse(manifest(b"abc").as_bytes()).expect("fixture");
    for name in [
        "talos-plugin.toml",
        "assets/manifest.toml",
        "assets/talos-plugin.toml",
    ] {
        m.assets = vec![asset(name, 0)];
        assert!(container::read(&m, 512, &raw(b"abc", 3), &|| Ok(())).is_err());
    }
    for order in [
        ["assets/a", "assets/a/b"],
        ["assets/a/b", "assets/a"],
        ["assets/a", "assets/a"],
    ] {
        m.assets = order.map(|s| asset(s, 0)).into();
        assert!(container::read(&m, 512, &raw(b"abc", 3), &|| Ok(())).is_err());
    }
}

#[test]
fn version_is_checked_before_expansion() {
    let bytes = envelope(manifest(b"abc").as_bytes(), b"invalid frame");
    let error = |version| {
        PortableArchive::read_version(&bytes, version)
            .err()
            .expect("reject")
            .to_string()
    };
    assert_eq!(error("0.3.0"), "unexpected TBND version");
    assert_eq!(
        error("0.2.0"),
        PortableArchive::read(&bytes)
            .err()
            .expect("bad frame")
            .to_string()
    );
    assert_ne!(error("0.2.0"), error("0.3.0"));
}

#[test]
fn header_and_exact_lengths() {
    let good = tbnd("x", b"data");
    assert_eq!(container::split(&good).expect("valid").0, b"x");
    for end in 0..good.len() {
        assert!(container::split(&good[..end]).is_err());
    }
    for (offset, value) in [
        (0, 0u32),
        (4, 0),
        (4, 2),
        (8, 0),
        (8, u32::MAX),
        (12, 0),
        (12, u32::MAX),
    ] {
        let mut changed = good.clone();
        changed[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        assert!(container::split(&changed).is_err());
    }
    assert!(container::split(&tbnd(&"x".repeat(1_048_576), b"a")).is_ok());
    assert!(container::split(&tbnd(&"x".repeat(1_048_577), b"a")).is_err());
    assert!(PortableArchive::read(&envelope(&[0xff], &raw(b"x", 1))).is_err());
    assert!(PortableArchive::read(b"PK\x03\x04old zip bytes").is_err());
    assert!(PortableArchive::read(&raw(b"x", 1)).is_err());
}

#[test]
fn frame_descriptor_window_and_exact_consumption() {
    let m = super::parse(manifest(b"abc").as_bytes()).expect("fixture");
    let read = |frame: &[u8]| container::read(&m, 512, frame, &|| Ok(()));
    let frame = raw(b"abc", 3);
    assert_eq!(
        read(&frame).expect("valid")["plugins/rust/provider.wasm"],
        b"abc"
    );
    // Reference Zstandard frame for 30 repetitions of "compressed test".
    let compressed =
        b"\x28\xb5\x2f\xfd\x60\xc2\x00\xb5\x00\x00\x78compressed test\x01\x00\xb0\xa2\xce\x3a";
    let plain = b"compressed test".repeat(30);
    let repeated = super::parse(manifest(&plain).as_bytes()).expect("compressed fixture");
    let decoded =
        container::read(&repeated, 512, compressed, &|| Ok(())).expect("compressed block");
    assert_eq!(decoded["plugins/rust/provider.wasm"], plain);
    for end in 0..frame.len() {
        assert!(read(&frame[..end]).is_err());
    }
    for offset in 0..4 {
        let mut changed = frame.clone();
        changed[offset] ^= 1;
        assert!(read(&changed).is_err());
    }
    for flag in [0, 0x81, 0x82, 0x83, 0x84, 0x88, 0x90] {
        let mut changed = frame.clone();
        changed[4] = flag;
        assert!(read(&changed).is_err());
    }
    let mut window = frame.clone();
    window[5] = 104;
    assert!(read(&window).is_ok());
    window[5] = 105;
    assert!(
        read(&window)
            .expect_err("window")
            .to_string()
            .contains("window")
    );
    for invalid in [
        raw(b"abc", 4),
        raw(b"ab", 3),
        raw(b"abcd", 3),
        raw(b"abd", 3),
        [frame.as_slice(), &[0]].concat(),
        [frame.as_slice(), &frame].concat(),
        [&[0x50, 0x2a, 0x4d, 0x18, 0, 0, 0, 0][..], &frame].concat(),
    ] {
        assert!(read(&invalid).is_err());
    }
}

#[test]
fn file_count_and_expansion_including_manifest_are_bounded() {
    let mut m = super::parse(manifest(b"abc").as_bytes()).expect("fixture");
    let frame = raw(b"abc", 3);
    m.assets = (0..254)
        .map(|i| asset(&format!("assets/a{i}"), 0))
        .collect();
    assert!(container::read(&m, 512, &frame, &|| Ok(())).is_ok());
    m.assets.push(asset("assets/more", 0));
    assert!(container::read(&m, 512, &frame, &|| Ok(())).is_err());
    for size in [64 * 1024 * 1024 + 1, usize::MAX] {
        m.assets = vec![asset("assets/large", size)];
        assert!(
            container::read(&m, 512, &frame, &|| Ok(()))
                .expect_err("size")
                .to_string()
                .contains("size exceeds")
        );
    }
    m.assets = (0..4)
        .map(|i| asset(&format!("assets/{i}"), 64 * 1024 * 1024))
        .collect();
    m.assets[0].size -= 3;
    assert!(
        container::read(&m, 512, &frame, &|| Ok(()))
            .expect_err("total")
            .to_string()
            .contains("size exceeds")
    );
}

#[test]
fn stop_between_blocks_and_bound_low_output_work() {
    let m = manifest(b"abc");
    let mut frame = raw(b"abc", 3);
    frame.splice(10..10, vec![0; 3 * 65_536]);
    let bytes = envelope(m.as_bytes(), &frame);
    let calls = std::cell::Cell::new(0);
    let error = PortableArchive::read_guarded(&bytes, &|| {
        calls.set(calls.get() + 1);
        calls.get() >= 12
    })
    .err()
    .expect("cancel");
    assert!(error.to_string().contains("cancelled"));
    assert_eq!(calls.get(), 12);
    let error = PortableArchive::read(&bytes).err().expect("work cap");
    assert!(error.to_string().contains("too many"), "{error}");
}

#[test]
fn rejects_extreme_nesting_without_parsing_a_guest() {
    for text in [
        format!("a = {}1{}", "[".repeat(4096), "]".repeat(4096)),
        format!("{}a = 1", "a.".repeat(4096)),
    ] {
        assert!(super::parse(text.as_bytes()).is_err());
    }
}

proptest! {
    #[test]
    fn envelope_round_trip_and_no_trailing_bytes(text in prop::collection::vec(any::<u8>(),1..512), data in prop::collection::vec(any::<u8>(),1..512)) {
        let mut bytes = envelope(&text, &data);
        prop_assert_eq!(container::split(&bytes).ok(), Some((text.as_slice(), data.as_slice())));
        bytes.push(0);
        prop_assert!(container::split(&bytes).is_err());
    }

    #[test]
    fn every_path_with_a_parent_segment_is_rejected(left in "[a-z]{0,12}", right in "[a-z]{0,12}") {
        let path = format!("{left}/../{right}");
        prop_assert!(!container::safe_path(&path));
    }

    #[test]
    fn canonical_versions_round_trip(major in any::<u64>(), minor in any::<u64>(), patch in any::<u64>()) {
        let valid = format!("{major}.{minor}.{patch}");
        prop_assert!(valid_version(&valid));
        let padded = format!("0{valid}");
        prop_assert!(!valid_version(&padded));
    }

    #[test]
    fn ids_are_single_path_segments(id in ".{0,70}") {
        if valid_id(&id) {
            prop_assert!(id.len() <= 64 && !id.contains(['.', '/', '\\']));
            prop_assert!(container::safe_path(&id));
        }
    }
}
