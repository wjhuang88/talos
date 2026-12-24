#[path = "../../../tests/fixtures/search-contract/mod.rs"]
mod contract;

#[test]
fn host_search_contract() {
    contract::replay(contract::fake);
}

#[test]
fn host_keeps_one_allowance_across_distinct_requests() {
    use contract::model::*;
    let mut host = Host::default();
    let mut gate = Gate {
        state: Control::Granted,
        tick: 0,
        remaining: 2,
    };
    for id in [1, 2] {
        let result = host.run(
            &[DEFAULT],
            &mut gate,
            id,
            b"DDG",
            |req| {
                assert_eq!(req, &[1, 2, id, 3, b'D', b'D', b'G']);
                contract::fake(req, "normal")
            },
            |_| {},
        );
        assert_eq!(result.expect("admitted").titles, ["a"]);
    }
    assert_eq!(gate.remaining, 0);
    assert_eq!(
        host.run(
            &[DEFAULT],
            &mut gate,
            3,
            b"DDG",
            |_| panic!("budget bypass"),
            |_| {}
        ),
        Err(Error::Budget)
    );
    assert_eq!(
        host.counts,
        Counts {
            calls: 2,
            reserved: 2,
            external: 0
        }
    );
}
