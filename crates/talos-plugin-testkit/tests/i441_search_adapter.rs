#[path = "../../../tests/fixtures/search-contract/adapter/mod.rs"]
mod adapter;
#[path = "../../../tests/fixtures/search-contract/adapter/corpus.rs"]
mod corpus;

use adapter::{Control, Error, Gate, Invocation};

#[test]
fn kit_checks_exact_frames() {
    corpus::replay(|frame, minor, body| {
        let mut golden = vec![1, minor, 7, body.len() as u8];
        golden.extend_from_slice(body);
        assert!(frame == golden, "request mismatch");
    });
}

#[test]
fn terminal_payload_is_never_an_operation() {
    for tag in [1, 2, 3] {
        let mut gate = Gate {
            state: Control::Fixture,
            tick: 0,
        };
        let mut host = Invocation::new(1);
        let result = host.parse(
            &[corpus::offer()],
            &mut gate,
            255,
            b"DDG",
            |_| vec![1, 2, 255, tag, 0],
            |_| {},
        );
        assert_eq!(result.err(), Some(Error::Malformed));
        assert_eq!(host.rejected_operations, 0);
    }
}
