use super::{container, valid_id, valid_version};
use proptest::prelude::*;
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

fn files(names: &[&str], bytes: &[u8]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for name in names {
        writer
            .start_file(
                *name,
                SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
            )
            .expect("test file");
        writer.write_all(bytes).expect("payload");
    }
    writer.finish().expect("test archive").into_inner()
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
    for name in [
        "talos-plugin.toml",
        "assets/manifest.toml",
        "assets/talos-plugin.toml",
    ] {
        assert!(container::read(&files(&["manifest.toml", name], b"x")).is_err());
    }
    for order in [["a", "a/b"], ["a/b", "a"]] {
        assert!(container::read(&files(&order, b"x")).is_err());
    }
}

#[test]
fn reject_malformed_headers_crc_duplicate_names_and_special_files() {
    let good = files(&["alpha", "bravo"], b"data");
    assert_eq!(container::read(&good).expect("valid").len(), 2);
    let mut duplicate = good.clone();
    for (i, _) in good.windows(5).enumerate().filter(|(_, w)| *w == b"bravo") {
        duplicate[i..i + 5].copy_from_slice(b"alpha");
    }
    assert!(container::read(&duplicate).is_err());
    let header = good
        .windows(4)
        .position(|w| w == b"PK\x01\x02")
        .expect("central directory");
    for (offset, value) in [(30, b'x'), (35, b'y'), (6, 1), (header + 8, 1)] {
        let mut damaged = good.clone();
        damaged[offset] = value;
        assert!(container::read(&damaged).is_err(), "offset {offset}");
    }
    for mode in [0o010644_u32, 0o020644, 0o060644, 0o120644, 0o140644] {
        let mut special = good.clone();
        special[header + 5] = 3;
        special[header + 38..header + 42].copy_from_slice(&(mode << 16).to_le_bytes());
        assert!(container::read(&special).is_err(), "accepted mode {mode:o}");
    }
    for end in 0..good.len() {
        assert!(container::read(&good[..end]).is_err(), "truncated at {end}");
    }
}

#[test]
fn reject_spanned_or_ambiguous_directories_and_unlisted_headers() {
    let good = files(&["alpha", "bravo"], b"data");
    let end = good.len() - 22;
    let central = good
        .windows(4)
        .position(|w| w == b"PK\x01\x02")
        .expect("directory");
    let mut cases = Vec::new();
    let mut spanned = good.clone();
    spanned[end + 4] = 1;
    spanned[end + 6] = 1;
    cases.push(("nonzero disk", spanned));
    let mut remote = good.clone();
    remote[central + 34] = 1;
    cases.push(("entry on a different disk", remote));
    let mut inconsistent = good.clone();
    inconsistent[end + 10] = 3;
    cases.push(("inconsistent file counts", inconsistent));
    let mut repeated = good.clone();
    repeated.extend_from_slice(&good[central..]);
    cases.push(("second central directory", repeated));
    let mut trailer = good.clone();
    trailer.extend_from_slice(&good[..central]);
    cases.push(("local headers after footer", trailer));
    let mut volume_label = good.clone();
    volume_label[central + 5] = 0;
    volume_label[central + 38] = 8;
    cases.push(("DOS volume label", volume_label));
    let accepted: Vec<_> = cases
        .into_iter()
        .filter_map(|(label, bytes)| container::read(&bytes).is_ok().then_some(label))
        .collect();
    assert!(accepted.is_empty(), "unexpectedly accepted {accepted:?}");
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

#[test]
fn reject_false_sizes_and_real_oversized_manifests() {
    let good = files(&["manifest.toml", "data"], b"test");
    let header = good
        .windows(4)
        .position(|w| w == b"PK\x01\x02")
        .expect("central directory");
    for size in [0_u32, 3, 5, 1_048_577, u32::MAX] {
        let mut damaged = good.clone();
        for offset in [22, header + 24] {
            damaged[offset..offset + 4].copy_from_slice(&size.to_le_bytes());
        }
        assert!(container::read(&damaged).is_err(), "accepted size {size}");
    }
    let large = files(&["manifest.toml", "data"], &vec![b'x'; 1_048_577]);
    assert!(container::read(&large).is_err());
    let names: Vec<String> = (0..257).map(|i| format!("file{i}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    assert!(container::read(&files(&names[..256], b"x")).is_ok());
    assert!(container::read(&files(&names, b"x")).is_err());
}

#[test]
fn total_expansion_is_bounded_before_reading_any_payload() {
    let original = files(&["one", "two", "three", "four", "five"], b"x");
    let mut oversized = original.clone();
    for (index, signature) in original.windows(4).enumerate() {
        let offset = match signature {
            b"PK\x03\x04" => index + 22,
            b"PK\x01\x02" => index + 24,
            _ => continue,
        };
        oversized[offset..offset + 4].copy_from_slice(&(64_u32 * 1024 * 1024).to_le_bytes());
    }
    let error = container::read(&oversized).expect_err("five 64 MiB entries exceed total");
    assert!(error.to_string().contains("expanded ZIP size"), "{error}");
}

#[test]
fn bounded_zip64_fields_and_streaming_descriptors_are_accepted() {
    let mut archive = ZipWriter::new_stream(Vec::new());
    for name in ["one", "two"] {
        archive
            .start_file(
                name,
                SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
            )
            .expect("stream");
        archive.write_all(b"test").expect("data");
    }
    let encoded = archive.finish().expect("streamed archive").into_inner();
    assert_eq!(
        container::read(&encoded).expect("descriptor")["one"],
        b"test"
    );
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    for name in ["one", "two"] {
        archive
            .start_file(name, SimpleFileOptions::default().large_file(true))
            .expect("zip64");
        archive.write_all(b"test").expect("data");
    }
    let encoded = archive.finish().expect("ZIP64 archive").into_inner();
    assert_eq!(container::read(&encoded).expect("ZIP64")["two"], b"test");
}

proptest! {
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
