use super::*;
use serde_json::{Value, json};
use std::{cell::Cell, fs};
use talos_core::computer::{ComputerFailure, ComputerOperation, ComputerRequest, ComputerSuccess};

const NAME: &str = "test.computer";
const SESSION: &str = "0123456789abcdef0123456789abcdef";
// The Computer v1 vectors at d1df3c93 include the original final newline.
const REQUEST: &str =
    include_str!("../../../../talos-core/tests/fixtures/computer/v1/request.json");
const SUCCESS: &str =
    include_str!("../../../../talos-core/tests/fixtures/computer/v1/success.json");
const ERROR: &str = include_str!("../../../../talos-core/tests/fixtures/computer/v1/error.json");

fn exchange() -> Vec<Value> {
    let handshake = |kind| {
        json!({"session": SESSION, "type": kind, "major": 1,
        "minor": 0, "capability": NAME, "max_frame": MAX_FRAME})
    };
    vec![
        handshake("hello"),
        handshake("ready"),
        json!({"session": SESSION, "type": "request", "id": 1, "timeout_ms": 1, "payload": REQUEST}),
        json!({"session": SESSION, "type": "result", "id": 1, "payload": SUCCESS}),
        json!({"session": SESSION, "type": "stop"}),
        json!({"session": SESSION, "type": "stopped"}),
    ]
}

fn frame(data: &[u8]) -> Vec<u8> {
    let mut bytes = u32::try_from(data.len())
        .expect("fixture length")
        .to_be_bytes()
        .to_vec();
    bytes.extend(data);
    bytes
}

fn encode(messages: &[Value]) -> Vec<u8> {
    messages
        .iter()
        .flat_map(|v| frame(v.to_string().as_bytes()))
        .collect()
}

fn verify(bytes: &[u8]) -> Result<String, ProtocolError> {
    inspect(bytes, NAME, &|| Ok(()))
}

#[test]
fn computer_receipts_and_repeated_domain_requests_keep_original_bytes() {
    let mut messages = exchange();
    let request = messages[2].clone();
    messages.insert(4, request);
    messages[4]["id"] = 2.into();
    messages[4]["timeout_ms"] = 60_000.into();
    messages.insert(
        5,
        json!({"session": SESSION, "type": "error", "id": 2, "payload": ERROR}),
    );
    let bytes = encode(&messages);
    assert_eq!(
        verify(&bytes).as_deref(),
        Ok("offline-only protocol=1.0 requests=2 results=1 errors=1\n")
    );
    let schema = serde_json::to_value(schemars::schema_for!(Frame)).expect("schema");
    let validator = jsonschema::validator_for(&schema).expect("validator");
    let mut rest = &bytes[..];
    for expected in [
        "hello", "ready", "request", "result", "request", "error", "stop", "stopped",
    ] {
        let message = decode(&mut rest, MAX_FRAME, &validator).expect("frame");
        match (expected, message) {
            ("request", Frame::Request { payload, .. }) => {
                assert_eq!(payload, REQUEST);
                let request = ComputerRequest::parse(payload.as_bytes()).expect("domain request");
                assert!(matches!(
                    request.into_operation(),
                    ComputerOperation::FocusWindow(_)
                ));
            }
            ("result", Frame::Result(reply)) => {
                assert_eq!(reply.payload, SUCCESS);
                assert!(matches!(
                    serde_json::from_str::<ComputerSuccess>(&reply.payload).expect("success"),
                    ComputerSuccess::Completed {}
                ));
            }
            ("error", Frame::Error(reply)) => {
                assert_eq!(reply.payload, ERROR);
                assert_eq!(
                    serde_json::from_str::<ComputerFailure>(&reply.payload).expect("failure"),
                    ComputerFailure::StaleTarget
                );
            }
            ("hello", Frame::Hello(_))
            | ("ready", Frame::Ready(_))
            | ("stop", Frame::Stop { .. })
            | ("stopped", Frame::Stopped { .. }) => {}
            _ => panic!("wrong frame"),
        }
    }
    assert!(rest.is_empty());
    // The envelope must not discard a duplicate before the domain sees it.
    let ambiguous = REQUEST.replace("\"focus_window\":", "\"focus_window\":{},\"focus_window\":");
    messages[2]["payload"] = ambiguous.clone().into();
    assert!(verify(&encode(&messages)).is_ok());
    assert!(ComputerRequest::parse(ambiguous.as_bytes()).is_err());
}

#[test]
fn lost_reply_is_distinct_from_invalid_order_and_interrupted_check() {
    let messages = exchange();
    for (i, message) in messages.iter().enumerate() {
        let expected = if i == 3 { Indeterminate } else { Invalid };
        let mut part = encode(&messages[..i]);
        part.extend(frame(message.to_string().as_bytes()));
        part.pop();
        assert_eq!(verify(&part), Err(expected));
        assert_eq!(
            verify(&encode(&messages[..i])),
            Err(if i == 3 { Indeterminate } else { Invalid })
        );
    }
    for reason in ["cancelled", "timeout"] {
        let cancel = json!({"session": SESSION, "type": "cancel", "id": 1, "reason": reason});
        for index in [2, 3, 4] {
            let mut copy = messages.clone();
            copy.insert(index, cancel.clone());
            assert_eq!(
                verify(&encode(&copy)),
                Err(if index == 3 { Indeterminate } else { Invalid })
            );
        }
    }
    let mut extra = encode(&messages);
    extra.push(0);
    assert_eq!(verify(&extra), Err(Invalid));
    let calls = Cell::new(0);
    let result = inspect(&extra, NAME, &|| {
        calls.set(calls.get() + 1);
        if calls.get() == 7 {
            Err(Interrupted)
        } else {
            Ok(())
        }
    });
    assert_eq!(result, Err(Interrupted));
}

#[test]
fn reject_bad_shapes_duplicates_and_peers_at_the_right_step() {
    let messages = exchange();
    for (index, key, value) in [
        (0, "minor", json!(1)),
        (1, "major", json!(2)),
        (0, "capability", json!("test.other")),
        (1, "capability", json!("test.other")),
        (0, "major", json!(1.0)),
        (1, "minor", json!(false)),
        (2, "id", json!(0)),
        (2, "id", json!(2)),
        (2, "timeout_ms", json!(0)),
        (2, "timeout_ms", json!(60_001)),
        (2, "timeout_ms", json!("100")),
        (2, "payload", json!("")),
        (2, "payload", json!({})),
        (3, "id", json!(2)),
        (3, "payload", json!(null)),
        (3, "payload", json!("")),
        (3, "type", json!("request")),
        (3, "type", json!("stop")),
        (4, "type", json!("stopped")),
        (5, "type", json!("stop")),
    ] {
        let mut copy = messages.clone();
        copy[index][key] = value;
        assert_eq!(
            verify(&encode(&copy)),
            Err(if index == 3 { Indeterminate } else { Invalid })
        );
    }
    for (index, message) in messages.iter().enumerate() {
        let raw = message.to_string();
        for replacement in [
            raw.replacen(
                '{',
                r#"{"s\u0065ssion":"0123456789abcdef0123456789abcdef","#,
                1,
            ),
            raw.replacen('{', r#"{"type":"hello","#, 1),
            raw.replacen('{', r#"{"private":false,"#, 1),
            raw.replace(SESSION, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
            raw.replace(&format!(r#""session":"{SESSION}","#), ""),
        ] {
            assert_ne!(raw, replacement);
            let mut bytes = encode(&messages[..index]);
            bytes.extend(frame(replacement.as_bytes()));
            bytes.extend(encode(&messages[index + 1..]));
            assert_eq!(
                verify(&bytes),
                Err(if index == 3 { Indeterminate } else { Invalid })
            );
        }
    }
}

#[test]
fn exact_limits_and_framing() {
    let mut messages = exchange();
    let mut bytes = Vec::new();
    for (i, message) in messages.iter().enumerate() {
        let mut data = message.to_string().into_bytes();
        data.resize(if i < 2 { HANDSHAKE } else { MAX_FRAME }, b' ');
        bytes.extend(frame(&data));
    }
    assert!(verify(&bytes).is_ok());
    for index in [0, 1, 2, 3] {
        let mut data = messages[index].to_string().into_bytes();
        data.resize(if index < 2 { HANDSHAKE } else { MAX_FRAME } + 1, b' ');
        let mut bad = encode(&messages[..index]);
        bad.extend(frame(&data));
        bad.extend(encode(&messages[index + 1..]));
        assert_eq!(
            verify(&bad),
            Err(if index == 3 { Indeterminate } else { Invalid })
        );
    }
    for length in [0, 1023, MAX_FRAME + 1] {
        for index in [0, 1] {
            let mut bad = messages.clone();
            bad[index]["max_frame"] = length.into();
            assert_eq!(verify(&encode(&bad)), Err(Invalid));
        }
    }
    messages[0]["max_frame"] = HANDSHAKE.into();
    assert_eq!(verify(&encode(&messages)), Err(Invalid));
    messages[1]["max_frame"] = HANDSHAKE.into();
    assert!(verify(&encode(&messages)).is_ok());
    messages[2]["payload"] = "x".repeat(HANDSHAKE).into();
    assert_eq!(verify(&encode(&messages)), Err(Invalid));
    let mut messages = exchange();
    messages[2]["payload"] = "é".repeat(8192).into();
    messages[3]["payload"] = "é".repeat(8192).into();
    assert!(verify(&encode(&messages)).is_ok());
    messages[3]["payload"] = "é".repeat(8193).into();
    assert_eq!(verify(&encode(&messages)), Err(Indeterminate));
    messages[2]["payload"] = "é".repeat(8193).into();
    assert_eq!(verify(&encode(&messages)), Err(Invalid));
}

#[test]
fn only_sequential_requests_and_a_complete_shutdown_pass() {
    let mut messages = exchange();
    let mut calls = messages.split_off(2);
    let stop = calls.split_off(2);
    assert_eq!(
        verify(&[encode(&messages), encode(&stop)].concat()),
        Err(Invalid)
    );
    for id in 1..=33 {
        for message in &mut calls {
            message["id"] = id.into();
        }
        messages.extend(calls.clone());
        if id == 32 {
            assert!(verify(&[encode(&messages), encode(&stop)].concat()).is_ok());
        }
    }
    messages.extend(stop);
    assert_eq!(verify(&encode(&messages)), Err(Invalid));
    let mut messages = exchange();
    messages.splice(4..4, messages[2..4].to_vec());
    assert_eq!(verify(&encode(&messages)), Err(Invalid));
    for nonce in [
        "",
        "00000000000000000000000000000000",
        "abcdef",
        "0123456789ABCDEF0123456789ABCDEF",
    ] {
        let mut messages = exchange();
        for message in &mut messages {
            message["session"] = nonce.into();
        }
        assert_eq!(verify(&encode(&messages)), Err(Invalid));
    }
}

#[test]
fn file_limit_excess_bytes_and_interruption_precede_exchange() -> std::io::Result<()> {
    let root = tempfile::tempdir()?;
    let input = root.path().join("private.bin");
    let check = || check_protocol(&input, NAME, || false);
    assert_eq!(check(), Err(ProtocolError::File));
    assert_eq!(
        check_protocol(root.path(), NAME, || false),
        Err(ProtocolError::File)
    );
    let messages = exchange();
    let mut recording = encode(&messages[..3]);
    recording.resize(MAX_RECORDING, 0);
    fs::write(&input, &recording)?;
    assert_eq!(check(), Err(Indeterminate));
    let reads = Cell::new(0);
    assert_eq!(
        check_protocol(&input, NAME, || {
            reads.set(reads.get() + 1);
            reads.get() >= 3
        }),
        Err(Interrupted)
    );
    recording.push(0);
    fs::write(&input, recording)?;
    assert_eq!(check(), Err(ProtocolError::File));
    fs::write(&input, encode(&messages))?;
    assert!(check().is_ok());
    for capability in ["test.other", "language.rust", "test..computer", "test.CON"] {
        assert_eq!(check_protocol(&input, capability, || false), Err(Invalid));
    }
    #[cfg(unix)]
    {
        let link = root.path().join("link");
        std::os::unix::fs::symlink(&input, &link)?;
        assert_eq!(
            check_protocol(&link, NAME, || false),
            Err(ProtocolError::File)
        );
        assert_eq!(
            check_protocol(Path::new("/dev/null"), NAME, || false),
            Err(ProtocolError::File)
        );
    }
    Ok(())
}
