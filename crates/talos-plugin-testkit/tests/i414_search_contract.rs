#[path = "../../../tests/fixtures/search-contract/mod.rs"]
mod contract;

#[test]
fn kit_search_contract() {
    // Independently check framing at the Kit consumer, including the longest body.
    contract::replay(|request, mode| {
        assert_eq!(request[0], 1);
        assert!(request[1] <= 2);
        assert_eq!(request.len(), 4 + usize::from(request[3]));
        assert!(request.len() <= 36);
        let reply = contract::fake(request, mode);
        if mode == "normal" {
            let mut golden = b"\x01\x00\x00\x00\x01\x01a\x11https://ddg.test/".to_vec();
            golden[1..3].copy_from_slice(&request[1..3]);
            assert_eq!(reply, golden);
        }
        reply
    });
}

#[test]
fn kit_rejects_every_incomplete_prefix_and_trailing_byte() {
    use contract::model::decode;
    let bytes = b"\x01\x02\x07\x00\x01\x01a\x11https://ddg.test/";
    assert_eq!(decode(bytes, 2, 7).expect("golden row").titles, ["a"]);
    for end in 0..bytes.len() {
        assert!(decode(&bytes[..end], 2, 7).is_err());
    }
    for byte in 0..=u8::MAX {
        let mut extended = bytes.to_vec();
        extended.push(byte);
        assert!(decode(&extended, 2, 7).is_err());
    }
}
