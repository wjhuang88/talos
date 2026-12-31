//! Independent driver for the frozen I414 outcomes. Never log payloads.
use crate::adapter::{Control, Gate, Invocation, Offer};
const IDS: &str = "local authorized minor absent off collision pin major overlap inverted capability ungranted withdrawn stopped expired withdraw-during cancel-during expire-during step-limit step-over no-budget reused input-limit input-over output-limit output-over row-limit row-over title-limit title-over empty invalid bad-text bad-url wrong-version wrong-id two-terminals next-step typed-error";

pub fn offer() -> Offer {
    Offer {
        enabled: true,
        pin: 17,
        major: 1,
        min: 1,
        max: 3,
        features: 6,
    }
}

fn offers(name: &str) -> Vec<Offer> {
    let mut o = offer();
    match name {
        "ok" => {}
        "lower" => o.features = 2,
        "missing" => return vec![],
        "two" => return vec![o, o],
        "disabled" => o.enabled = false,
        "digest" => o.pin = 0,
        "v2" => o.major = 2,
        "newer" => o.min = 3,
        "reversed" => o.max = 0,
        "none" => o.features = 0,
        _ => panic!("unknown offer"),
    }
    vec![o]
}

// Construct replies from the fixture selector, never from the adapter's request.
fn canned(mode: &str, minor: u8) -> Vec<u8> {
    let mut data = vec![1, minor, 7, 0];
    let titles: &[&str] = match mode {
        "normal" | "truncated" | "bad-text" | "unsafe" | "version" | "mismatch" | "duplicate" => {
            &["a"]
        }
        "pair" => &["a", "b"],
        "triple" => &["a", "b", "c"],
        "empty" => &[],
        "title16" => &["abcdefghijklmnop"],
        "title17" => &["abcdefghijklmnopq"],
        "full" => &["abcdefghijk", "abcdefghijk"],
        "over" => &["abcdefghijkl", "abcdefghijk"],
        "operation" | "parse" => {
            data[3] = if mode == "parse" { 1 } else { 2 };
            return data;
        }
        _ => panic!("unknown response"),
    };
    data.push(titles.len() as u8);
    for title in titles {
        let destination = if mode == "unsafe" {
            "file:///private"
        } else {
            "https://ddg.test/"
        };
        for field in [*title, destination] {
            data.push(field.len() as u8);
            data.extend_from_slice(field.as_bytes());
        }
    }
    match mode {
        "version" => data[0] = 2,
        "mismatch" => data[2] = 6,
        "bad-text" => data[6] = 255,
        "duplicate" => data.extend_from_within(..),
        "truncated" => {
            data.pop();
        }
        _ => {}
    }
    data
}

pub fn replay(inspect: impl Fn(&[u8], u8, &[u8])) {
    let mut ids = IDS.split_whitespace();
    for line in include_str!("../cases.txt").lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        let [
            name,
            profile,
            control,
            mode,
            size,
            expected,
            calls,
            reserved,
            rejected,
        ]: [&str; 9] = fields.try_into().expect("case arity");
        assert!(ids.next() == Some(name), "inventory drift");
        let mut body = b"DDG".to_vec();
        body.resize(size.parse().expect("size"), b' ');
        let minor = if profile == "lower" { 1 } else { 2 };
        let offers = offers(profile);
        let mut gate = Gate {
            state: match control {
                "fixture" => Control::Fixture,
                "deny" => Control::Denied,
                "revoked" => Control::Revoked,
                "cancelled" => Control::Cancelled,
                "allow" | "twice" | "replay" | "expired" | "exhausted" | "cancel-during"
                | "expire-during" | "revoke-during" => Control::Granted,
                _ => panic!("unknown control"),
            },
            tick: if control == "expired" { 5 } else { 4 },
        };
        let mut host = Invocation::new(match control {
            "exhausted" => 0,
            "replay" => 2,
            _ if control.ends_with("-during") => 2,
            _ => 1,
        });
        let mut count = 0usize;
        let mut call = |id| {
            host.parse(
                &offers,
                &mut gate,
                id,
                &body,
                |frame| {
                    count += 1;
                    inspect(frame, minor, &body);
                    canned(mode, minor)
                },
                |g| match control {
                    "revoke-during" => g.state = Control::Revoked,
                    "cancel-during" => g.state = Control::Cancelled,
                    "expire-during" => g.tick = 5,
                    _ => {}
                },
            )
        };
        let mut result = call(7);
        if matches!(control, "twice" | "replay") {
            assert!(result.is_ok(), "{name}: first call");
            result = call(if control == "twice" { 8 } else { 7 });
        }
        if control.ends_with("-during") {
            assert!(
                result.is_err() && call(8).err() == result.as_ref().err().copied(),
                "{name}: state reset"
            );
        }
        // Commas separate expected rows in the frozen corpus. Never flatten actual rows.
        let matches = match result {
            Ok(rows) => expected.split_once(':').is_some_and(|(version, titles)| {
                version.parse::<u8>() == Ok(rows.minor)
                    && rows.titles.iter().map(String::as_str).eq(titles.split(','))
            }),
            Err(e) => format!("{e:?}") == expected,
        };
        assert!(matches, "{name}: outcome mismatch");
        assert_eq!(
            [count, host.reserved, host.rejected_operations],
            [calls, reserved, rejected].map(|s| s.parse::<usize>().expect("count")),
            "{name}"
        );
    }
    assert!(ids.next().is_none(), "missing cases");
}
