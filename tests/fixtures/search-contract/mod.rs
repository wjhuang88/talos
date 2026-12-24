//! Shared private test fixture for I414.
pub mod model;
use model::*;
use std::collections::BTreeSet;

const CORPUS: &str = include_str!("cases.txt");
// Inventory is deliberately independent of the case file.
const IDS: &str = "local authorized minor absent off collision pin major overlap inverted capability
ungranted withdrawn stopped expired withdraw-during cancel-during expire-during step-limit step-over
no-budget reused input-limit input-over output-limit output-over row-limit row-over title-limit
title-over empty invalid bad-text bad-url wrong-version wrong-id two-terminals next-step typed-error";

fn offers(name: &str) -> Option<Vec<Offer>> {
    let mut one = DEFAULT;
    match name {
        "ok" => {}
        "lower" => one.rows = 2,
        "missing" => return Some(vec![]),
        "two" => return Some(vec![one, one]),
        "disabled" => one.enabled = false,
        "digest" => one.digest = 0,
        "v2" => one.major = 2,
        "newer" => one.min = 3,
        "reversed" => one.max = 0,
        "none" => one.rows = 0,
        _ => return None,
    }
    Some(vec![one])
}

pub fn fake(request: &[u8], mode: &str) -> Vec<u8> {
    let [1, minor, id, len, body @ ..] = request else {
        panic!("invalid request header")
    };
    assert_eq!(usize::from(*len), body.len());
    assert!(body.starts_with(b"DDG") && body[3..].iter().all(|b| *b == b' '));
    let mut reply = vec![1, *minor, *id, 0];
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
            reply[3] = if mode == "parse" { 1 } else { 2 };
            return reply;
        }
        _ => panic!("unknown reply fixture"),
    };
    reply.push(titles.len() as u8);
    for title in titles {
        reply.push(title.len() as u8);
        reply.extend_from_slice(title.as_bytes());
        let url = if mode == "unsafe" {
            "file:///private"
        } else {
            "https://ddg.test/"
        };
        reply.push(url.len() as u8);
        reply.extend_from_slice(url.as_bytes());
    }
    match mode {
        "version" => reply[0] = 2,
        "mismatch" => reply[2] ^= 1,
        "bad-text" => reply[6] = 0xff,
        "duplicate" => reply.extend_from_within(..),
        "truncated" => {
            reply.pop();
        }
        "full" => assert_eq!(reply.len(), 65),
        "over" => assert_eq!(reply.len(), 66),
        _ => {}
    }
    reply
}

type Parser = fn(&[u8], &str) -> Vec<u8>;

fn run(fields: &[&str], parser: Parser) -> Option<String> {
    let [_, offer, control, mode, size, ..] = fields else {
        return None;
    };
    let offers = offers(offer)?;
    if !size.bytes().all(|c| c.is_ascii_digit()) || size.starts_with('0') {
        return None;
    }
    let size = size.parse::<u8>().ok()?;
    if !(3..=33).contains(&size) {
        return None;
    }
    // Validate the response selector even on pre-dispatch refusal cases.
    if !matches!(
        *mode,
        "normal"
            | "truncated"
            | "bad-text"
            | "unsafe"
            | "version"
            | "mismatch"
            | "duplicate"
            | "pair"
            | "triple"
            | "empty"
            | "title16"
            | "title17"
            | "full"
            | "over"
            | "operation"
            | "parse"
    ) {
        return None;
    }
    let mut body = b"DDG".to_vec();
    body.resize(size.into(), b' ');
    let mut gate = Gate {
        state: Control::Granted,
        tick: 4,
        remaining: 1,
    };
    match *control {
        "fixture" => gate.state = Control::Fixture,
        "deny" => gate.state = Control::Denied,
        "revoked" => gate.state = Control::Revoked,
        "cancelled" => gate.state = Control::Cancelled,
        "expired" => gate.tick = 5,
        "exhausted" => gate.remaining = 0,
        "replay" => gate.remaining = 2,
        "allow" | "twice" | "cancel-during" | "expire-during" | "revoke-during" => {}
        _ => return None,
    }
    if control.ends_with("-during") {
        gate.remaining = 2;
    }
    let mut host = Host::default();
    let mut call = |id| {
        host.run(
            &offers,
            &mut gate,
            id,
            &body,
            |req| parser(req, mode),
            |g| match *control {
                "revoke-during" => g.state = Control::Revoked,
                "cancel-during" => g.state = Control::Cancelled,
                "expire-during" => g.tick = 5,
                _ => {}
            },
        )
    };
    let mut result = call(7);
    if matches!(*control, "twice" | "replay") {
        result.ok()?;
        result = call(if *control == "twice" { 8 } else { 7 });
    }
    if control.ends_with("-during") {
        // Another correlation still cannot bypass the stopped invocation.
        if call(8) != result {
            return None;
        }
    }
    let status = match result {
        Ok(rows) => format!("{}:{}", rows.minor, rows.titles.join(",")),
        Err(e) => format!("{e:?}"),
    };
    let c = host.counts;
    Some(format!(
        "{status} {} {} {}",
        c.calls, c.reserved, c.external
    ))
}

fn verify(corpus: &str, parser: Parser) -> bool {
    let mut missing: BTreeSet<_> = IDS.split_whitespace().collect();
    for line in corpus.lines() {
        let fields: Vec<_> = line.split(' ').collect();
        if fields.len() != 9 || fields.contains(&"") || !missing.remove(fields[0]) {
            return false;
        }
        let Some(actual) = run(&fields[..5], parser) else {
            return false;
        };
        if actual != fields[5..].join(" ") {
            eprintln!("unexpected outcome for case {}", fields[0]);
            return false;
        }
    }
    missing.is_empty()
}

pub fn replay(parser: Parser) {
    assert!(verify(CORPUS, parser), "I414 inventory or result mismatch");
}

#[test]
fn reject_corpus_drift() {
    let first = CORPUS.lines().next().expect("fixture inventory");
    assert!(!verify(
        &CORPUS.lines().skip(1).collect::<Vec<_>>().join("\n"),
        fake
    ));
    assert!(!verify(&format!("{CORPUS}{first}\n"), fake));
    assert!(!verify(&CORPUS.replacen("fixture", "?", 1), fake));
    assert!(!verify(&CORPUS.replacen("2:a", "2:wrong", 1), fake));
    assert!(!verify(CORPUS, |req, _| fake(req, "empty")));
    assert!(!verify(
        &CORPUS.replace("missing allow normal", "missing allow mystery"),
        fake
    ));
}

#[test]
fn reject_payloads_on_bare_terminal_tags() {
    for (tag, expected) in [(1, Error::Parse), (2, Error::Operation)] {
        let terminal = [1, 2, 7, tag];
        assert_eq!(decode(&terminal, 2, 7), Err(expected));
        for extra in [&[0][..], &terminal, &[1, 2, 7, 0, 0]] {
            let mut host = Host::default();
            let mut gate = Gate {
                state: Control::Fixture,
                tick: 0,
                remaining: 1,
            };
            let result = host.run(
                &[DEFAULT],
                &mut gate,
                7,
                b"DDG",
                |_| [terminal.as_slice(), extra].concat(),
                |_| {},
            );
            assert_eq!(result, Err(Error::Malformed));
            assert_eq!(
                host.counts,
                Counts {
                    calls: 1,
                    reserved: 1,
                    external: 0
                }
            );
        }
    }
}
