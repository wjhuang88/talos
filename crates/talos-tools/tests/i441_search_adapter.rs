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

#[test]
fn fallible_parser_keeps_execution_errors_and_spends_once() {
    use adapter::Failure;
    let mut host = Invocation::new(1);
    let mut gate = Gate {
        state: Control::Granted,
        tick: 0,
    };
    let mut run = |id| {
        host.try_parse(
            &[corpus::offer()],
            &mut gate,
            id,
            b"DDG",
            |_| Err("trap"),
            |_| {},
        )
        .err()
    };
    assert_eq!(run(7), Some(Failure::Execution("trap")));
    assert_eq!(run(7), Some(Failure::Host(Error::Replay, None)));
    assert_eq!(run(8), Some(Failure::Host(Error::Budget, None)));
    assert_eq!(host.reserved, 1);
}

#[test]
fn stopped_host_discards_late_bytes_and_retains_concurrent_failure() {
    use adapter::Failure;
    for reply in [Ok(vec![1, 2, 7, 1]), Err("deadline")] {
        let cause = reply.as_ref().err().copied();
        let mut gate = Gate {
            state: Control::Granted,
            tick: 0,
        };
        let result = Invocation::new(1).try_parse(
            &[corpus::offer()],
            &mut gate,
            7,
            b"DDG",
            |_| reply,
            |gate| gate.state = Control::Revoked,
        );
        assert_eq!(result.err(), Some(Failure::Host(Error::Revoked, cause)));
    }
}
