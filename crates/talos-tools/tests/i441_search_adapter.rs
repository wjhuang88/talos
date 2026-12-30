#[path = "../../../tests/fixtures/search-contract/adapter/mod.rs"]
mod adapter;
#[path = "../../../tests/fixtures/search-contract/adapter/corpus.rs"]
mod corpus;

use adapter::{Control, Error, Gate, Invocation};

#[test]
fn host_admission_and_ledger() {
    corpus::replay(|request, minor, body| {
        assert!(request.starts_with(&[1, minor, 7, body.len() as u8]));
        assert!(&request[4..] == body);
    });
}

#[test]
fn malformed_reply_does_not_refund_or_release_id() {
    let mut host = Invocation::new(1);
    let mut gate = Gate {
        state: Control::Granted,
        tick: 0,
    };
    let offers = [corpus::offer()];
    let mut run = |id| {
        host.parse(&offers, &mut gate, id, b"DDG", |_| vec![], |_| {})
            .err()
    };
    assert_eq!(run(0), Some(Error::Malformed));
    assert_eq!(run(0), Some(Error::Replay));
    assert_eq!(run(255), Some(Error::Budget));
    assert_eq!(host.reserved, 1);
}
