//! I324: fixed supplied-byte probes for the locked gix attribute matcher.
//! Not a new selector or a production macro admission policy.

use gix_attributes::glob::pattern::Case;
use gix_attributes::search::{MetadataCollection, Outcome};
use std::path::Path;

fn selected(layers: [&[u8]; 5], path: &str) -> Option<String> {
    let mut search = gix_attributes::Search::default();
    let mut metadata = MetadataCollection::default();
    let names = [
        "system-attributes",
        "global-attributes",
        ".gitattributes",
        "nested/.gitattributes",
        "info-attributes",
    ];
    for (name, bytes) in names.into_iter().zip(layers) {
        // Paths are repository-relative; the matcher derives the source
        // directory base from the parent of name relative to this root.
        let root = name.ends_with(".gitattributes").then(|| Path::new(""));
        let allow_macros = name != "nested/.gitattributes";
        search
            .add_patterns_buffer(bytes, name.into(), root, &mut metadata, allow_macros)
            .expect("fixed in-memory fixture");
    }
    let mut outcome = Outcome::default();
    outcome.initialize_with_selection(&metadata, ["filter"]);
    search.pattern_matching_relative_path(path.into(), Case::Sensitive, Some(false), &mut outcome);
    let mut matches = outcome
        .iter_selected()
        .filter(|entry| entry.location.source.is_some());
    let result = matches.next().map(|entry| entry.assignment.to_string());
    assert!(matches.next().is_none(), "one selected attribute");
    result
}

fn check(layers: [&[u8]; 5], path: &str, expected: Option<&str>) {
    assert_eq!(selected(layers, path).as_deref(), expected);
}

#[test]
fn cross_layer_macro_definition_and_use() {
    check(
        [
            b"",
            b"[attr]shared filter=global\n",
            b"*.txt shared\n",
            b"",
            b"",
        ],
        "file.txt",
        Some("filter=global"),
    );
    check(
        [
            b"",
            b"*.txt shared\n",
            b"[attr]shared filter=root\n",
            b"",
            b"",
        ],
        "file.txt",
        Some("filter=root"),
    );
    check(
        [
            b"*.txt shared\n",
            b"[attr]shared filter=global\n",
            b"[attr]shared filter=root\n",
            b"",
            b"[attr]shared filter=info\n",
        ],
        "file.txt",
        Some("filter=info"),
    );
    check(
        [
            b"",
            b"*.txt shared\n",
            b"[attr]shared filter=root\n",
            b"",
            b"[attr]shared filter=info\n",
        ],
        "file.txt",
        Some("filter=info"),
    );
}

#[test]
fn later_macro_and_same_line_assignment_precedence() {
    check(
        [
            b"",
            b"",
            b"[attr]shared filter=first\n[attr]shared filter=second\n*.txt shared\n",
            b"",
            b"",
        ],
        "file.txt",
        Some("filter=second"),
    );
    check(
        [
            b"",
            b"[attr]shared filter=global\n",
            b"*.txt shared filter=direct\n",
            b"",
            b"",
        ],
        "file.txt",
        Some("filter=direct"),
    );
}

#[test]
fn unset_and_reset_are_not_macro_expansion() {
    check(
        [
            b"",
            b"[attr]shared filter=global\n*.txt shared\n",
            b"*.txt -shared\n",
            b"",
            b"",
        ],
        "file.txt",
        None,
    );
    check(
        [
            b"",
            b"[attr]shared filter=global\n",
            b"*.txt shared\n",
            b"",
            b"*.txt !filter\n",
        ],
        "file.txt",
        Some("!filter"),
    );
}

#[test]
fn nested_macro_definition_does_not_override_root() {
    let layers: [&[u8]; 5] = [
        b"",
        b"",
        b"[attr]shared filter=root\n",
        b"[attr]shared filter=nested\n/file.txt shared\n",
        b"",
    ];
    for (path, expected) in [
        ("nested/file.txt", Some("filter=root")),
        ("file.txt", None),
        ("sibling/file.txt", None),
        ("nested/deep/file.txt", None),
    ] {
        check(layers, path, expected);
    }
}

#[test]
fn finite_macro_chain_and_cycle() {
    check(
        [
            b"",
            b"",
            b"[attr]outer inner\n[attr]inner filter=chain\n*.txt outer\n",
            b"",
            b"",
        ],
        "file.txt",
        Some("filter=chain"),
    );
    check(
        [
            b"",
            b"",
            b"[attr]outer inner\n[attr]inner outer filter=cycle\n*.txt outer\n",
            b"",
            b"",
        ],
        "file.txt",
        Some("filter=cycle"),
    );
}
