//! L1 profile/decision checks, L2 ordering with a controlled clock, L3 local I/O.
use super::publisher_review::{Operation, review, review_at};
use super::*;

const RUST: &str = "talos-language-rust";
const PYTHON: &str = "talos-language-python";
const NOW: i64 = 1_800_000_000;

struct Desk {
    _temp: tempfile::TempDir,
    dir: PathBuf,
    inputs: PathBuf,
}

impl Desk {
    fn new() -> Test<Self> {
        let temp = tempfile::tempdir()?;
        let base = temp.path().canonicalize()?;
        let dir = base.join("review");
        let inputs = base.join("public");
        local::mkdir(&dir)?;
        local::mkdir(&inputs)?;
        Ok(Self {
            _temp: temp,
            dir,
            inputs,
        })
    }

    fn run(&self, head: &str, id: &str, op: Operation<'_>, at: i64) -> Result<Value> {
        let receipt = review_at(&self.dir, head, id, op, || at)?;
        serde_json::from_slice(&receipt).map_err(|_| Error::Profile)
    }

    fn start(&self, head: &str, id: &str, bytes: &[u8], at: i64) -> Result<Value> {
        let path = self.inputs.join("1.root.json");
        fs::write(&path, bytes)?;
        self.run(
            head,
            id,
            Operation::Challenge {
                root: &path,
                pin: &digest(bytes),
            },
            at,
        )
    }

    fn submit(&self, head: &str, id: &str, proof: &[u8], at: i64) -> Result<Value> {
        let path = self.inputs.join("proof.json");
        fs::write(&path, proof)?;
        self.run(head, id, Operation::Prove(&path), at)
    }
}

fn head(receipt: &Value) -> &str {
    receipt["head"].as_str().expect("journal hash")
}

fn keys() -> [SigningKey; 8] {
    std::array::from_fn(|_| key())
}

fn initial(keys: &[SigningKey; 8]) -> Value {
    let mut root = role("root", 1);
    root["consistent_snapshot"] = json!(true);
    for (role, group, threshold) in [
        ("root", &keys[..3], 2),
        ("targets", &keys[3..6], 2),
        ("snapshot", &keys[6..7], 1),
        ("timestamp", &keys[7..], 1),
    ] {
        for k in group {
            root["keys"][key_id(k)] = public(k);
        }
        root["roles"][role] =
            json!({"threshold":threshold, "keyids":group.iter().map(key_id).collect::<Vec<_>>()});
    }
    root
}

fn signed_root(keys: &[SigningKey; 8]) -> Vec<u8> {
    sign(&initial(keys), &[&keys[0], &keys[1]])
}

fn proof(receipt: &Value, keys: &[SigningKey]) -> Test<Value> {
    let challenge = &receipt["challenge"];
    let mut message = b"TALOS-PREVIEW-PUBLISHER-V1\n".to_vec();
    message.extend(canonical(challenge)?);
    let mut signatures: Vec<_> = keys
        .iter()
        .map(|k| {
            json!({
                "keyid": key_id(k),"sig":hex::encode(k.sign(&message).to_bytes())
            })
        })
        .collect();
    signatures.sort_by_key(|s| s["keyid"].to_string());
    Ok(json!({
        "bundle_id":challenge["bundle_id"],
        "challenge_sha256":digest(&message),
        "root_sha256":challenge["initial_root_sha256"],
        "signatures":signatures
    }))
}

#[test]
fn quorum_proves_possession_only_and_revocation_is_terminal() -> Test {
    let desk = Desk::new()?;
    let rust = keys();
    let root = signed_root(&rust);
    let c = desk.start("empty", RUST, &root, NOW)?;
    let nonce = c["challenge"]["nonce"].as_str().ok_or("nonce")?;
    assert!(valid_hash(nonce));
    assert_eq!(c["status"], "pending");
    assert_eq!(
        c["challenge"],
        json!({
            "applicant":"github:user:6157210", "repository_id":1492908369,
            "origin":"https://github.com/wjhuang88/talos-plugins/releases/download/",
            "purpose":"language-developer-preview", "audience":"Talos", "bundle_id":RUST,
            "initial_root_sha256":digest(&root), "current_root_version":1, "current_root_sha256":digest(&root),
            "issued_at":NOW, "expires_at":NOW+1800, "nonce":nonce
        })
    );
    let evidence = digest(b"separate grant");
    let grant = Operation::Grant {
        expires_at: NOW + 600,
        evidence: &evidence,
    };
    assert!(matches!(
        desk.run(head(&c), RUST, grant, NOW),
        Err(Error::Conflict)
    ));
    let proof = proof(&c, &rust[3..5])?;
    assert_eq!(c["challenge_sha256"], proof["challenge_sha256"]);
    let data = canonical(&proof)?;
    let accepted = desk.submit(head(&c), RUST, &data, NOW + 1)?;
    assert_eq!(accepted["status"], "verified");
    assert_eq!(accepted["evidence_sha256"], Value::Null);
    assert!(matches!(
        desk.submit(head(&accepted), RUST, &data, NOW + 1),
        Err(Error::Replay)
    ));
    assert!(matches!(
        desk.run(head(&c), RUST, grant, NOW + 2),
        Err(Error::Replay)
    ));
    for limit in [NOW + 2, NOW + 2 + 30 * 86400 + 1, i64::MAX] {
        assert!(matches!(
            desk.run(
                head(&accepted),
                RUST,
                Operation::Grant {
                    expires_at: limit,
                    evidence: &evidence
                },
                NOW + 2
            ),
            Err(Error::Expired)
        ));
    }
    assert!(matches!(
        desk.run(
            head(&accepted),
            RUST,
            Operation::Grant {
                expires_at: NOW + 600,
                evidence: ""
            },
            NOW + 2
        ),
        Err(Error::Consent)
    ));
    let decision = desk.run(head(&accepted), RUST, grant, NOW + 2)?;
    assert_eq!(decision["status"], "granted");
    assert_eq!(decision["evidence_sha256"], evidence);
    assert_eq!(decision["expires_at"], NOW + 600);
    assert_eq!(
        desk.run(head(&decision), RUST, Operation::Status, NOW + 599)?,
        decision
    );
    assert_eq!(
        desk.run(head(&decision), RUST, Operation::Status, NOW + 600)?["status"],
        "expired"
    );
    let revoke = digest(b"maintainer withdrawal");
    let closed = desk.run(head(&decision), RUST, Operation::Revoke(&revoke), NOW + 601)?;
    assert_eq!(closed["status"], "revoked");
    assert_eq!(closed["evidence_sha256"], revoke);
    for op in [
        Operation::Revoke(&revoke),
        Operation::Grant {
            expires_at: NOW + 900,
            evidence: &evidence,
        },
    ] {
        assert!(matches!(
            desk.run(head(&closed), RUST, op, NOW + 602),
            Err(Error::Conflict)
        ));
    }
    assert!(matches!(
        desk.start(head(&closed), RUST, &root, NOW + 2000),
        Err(Error::Conflict)
    ));
    assert_eq!(
        head(&closed),
        digest(&fs::read(desk.dir.join("0004.json"))?)
    );
    assert_eq!(
        desk.run(head(&closed), RUST, Operation::Status, NOW + 2001)?,
        closed
    );
    Ok(())
}

#[test]
fn independent_roots_and_an_interleaved_application_share_one_checkpoint() -> Test {
    let desk = Desk::new()?;
    let rust = keys();
    let python = keys();
    let mut overlapped = keys();
    overlapped[6] = rust[7].clone();
    let first = desk.start("empty", RUST, &signed_root(&rust), NOW)?;
    assert!(matches!(
        desk.start(head(&first), PYTHON, &signed_root(&overlapped), NOW),
        Err(Error::Key)
    ));
    let second = desk.start(head(&first), PYTHON, &signed_root(&python), NOW)?;
    assert_ne!(first["challenge"]["nonce"], second["challenge"]["nonce"]);
    let r = canonical(&proof(&first, &rust[3..6])?)?;
    let p = canonical(&proof(&second, &python[3..5])?)?;
    assert!(matches!(
        desk.submit(head(&second), PYTHON, &r, NOW),
        Err(Error::Signature)
    ));
    let seen = desk.submit(head(&second), PYTHON, &p, NOW)?;
    assert!(matches!(
        desk.submit(head(&second), RUST, &r, NOW),
        Err(Error::Replay)
    ));
    let both = desk.submit(head(&seen), RUST, &r, NOW)?;
    let closed = desk.run(
        head(&both),
        RUST,
        Operation::Revoke(&digest(b"declined")),
        NOW,
    )?;
    let other = desk.run(head(&closed), PYTHON, Operation::Status, NOW)?;
    assert_eq!(other["status"], "verified");
    assert_eq!(other["challenge"], second["challenge"]);
    assert_eq!(other["head"], closed["head"]);
    Ok(())
}

#[test]
fn only_an_independently_pinned_current_initial_policy_can_open_a_challenge() -> Test {
    let desk = Desk::new()?;
    let k = keys();
    let root = signed_root(&k);
    let path = desk.inputs.join("1.root.json");
    fs::write(&path, &root)?;
    let wrong = digest(b"other");
    let bad_pin = Operation::Challenge {
        root: &path,
        pin: &wrong,
    };
    assert!(matches!(
        review(&desk.dir, "empty", RUST, bad_pin),
        Err(Error::Pin)
    ));
    assert!(matches!(
        desk.start("empty", "other", &root, NOW),
        Err(Error::Identity)
    ));
    let body = initial(&k);
    assert!(matches!(
        desk.start("empty", RUST, &sign(&body, &[&k[0]]), NOW),
        Err(Error::Signature)
    ));
    for field in [
        "/version",
        "/roles/targets/threshold",
        "/roles/root/threshold",
        "/expires",
    ] {
        let mut changed = body.clone();
        *changed.pointer_mut(field).ok_or("missing field")? = match field {
            "/version" => json!(2),
            "/expires" => json!(Timestamp::from_second(NOW + 1799)?.to_string()),
            _ => json!(1),
        };
        let invalid = sign(&changed, &[&k[0], &k[1]]);
        assert!(matches!(
            desk.start("empty", RUST, &invalid, NOW),
            Err(Error::Pin | Error::Key | Error::Expired)
        ));
    }
    let mut newline = root.clone();
    newline.push(b'\n');
    assert!(matches!(
        desk.start("empty", RUST, &newline, NOW),
        Err(Error::Profile)
    ));
    assert!(!desk.dir.join("0001.json").exists());
    let mut short = body;
    short["expires"] = json!(Timestamp::from_second(NOW + 1800)?.to_string());
    let receipt = desk.start("empty", RUST, &sign(&short, &[&k[0], &k[1]]), NOW)?;
    let proof = canonical(&proof(&receipt, &k[3..5])?)?;
    let verified = desk.submit(head(&receipt), RUST, &proof, NOW)?;
    let decision = Operation::Grant {
        expires_at: NOW + 1801,
        evidence: &digest(b"ok"),
    };
    assert!(matches!(
        desk.run(head(&verified), RUST, decision, NOW),
        Err(Error::Expired)
    ));
    assert_eq!(
        desk.run(head(&verified), RUST, Operation::Status, NOW + 1800)?["status"],
        "expired"
    );
    Ok(())
}

#[test]
fn noncanonical_or_insufficient_signatures_cannot_consume_the_challenge() -> Test {
    let desk = Desk::new()?;
    let k = keys();
    let c = desk.start("empty", PYTHON, &signed_root(&k), NOW)?;
    let mut bad = vec![
        proof(&c, &k[..2])?,
        proof(&c, &k[3..4])?,
        proof(&c, &k[4..7])?,
    ];
    let valid = proof(&c, &k[3..5])?;
    for field in ["bundle_id", "challenge_sha256", "root_sha256", "unknown"] {
        let mut copy = valid.clone();
        copy[field] = json!(digest(b"different"));
        bad.push(copy);
    }
    for field in [
        "applicant",
        "origin",
        "audience",
        "purpose",
        "nonce",
        "current_root_version",
    ] {
        let mut copy = c.clone();
        copy["challenge"][field] = json!("other");
        let mut modified = proof(&copy, &k[3..5])?;
        modified["challenge_sha256"] = valid["challenge_sha256"].clone();
        bad.push(modified);
    }
    let mut duplicate = valid.clone();
    duplicate["signatures"][0] = duplicate["signatures"][1].clone();
    bad.push(duplicate);
    let mut unsorted = valid.clone();
    unsorted["signatures"]
        .as_array_mut()
        .ok_or("signatures")?
        .reverse();
    bad.push(unsorted);
    let mut extra = proof(&c, &k[3..6])?;
    extra["signatures"][1]["sig"] = json!("00".repeat(64));
    bad.push(extra);
    for value in bad {
        assert!(matches!(
            desk.submit(head(&c), PYTHON, &canonical(&value)?, NOW),
            Err(Error::Signature | Error::Profile)
        ));
    }
    let raw = canonical(&valid)?;
    let text = std::str::from_utf8(&raw)?;
    for malformed in [
        format!("{text}\n"),
        format!("{{\"bundle_id\":\"{PYTHON}\",{}", &text[1..]),
        "x".repeat(4097),
    ] {
        assert!(matches!(
            desk.submit(head(&c), PYTHON, malformed.as_bytes(), NOW),
            Err(Error::Profile | Error::Integrity)
        ));
    }
    assert!(!desk.dir.join("0002.json").exists());
    assert_eq!(
        desk.submit(head(&c), PYTHON, &raw, NOW)?["status"],
        "verified"
    );
    Ok(())
}

#[test]
fn expiry_at_commit_does_not_consume_proof_and_reissue_keeps_the_root() -> Test {
    let desk = Desk::new()?;
    let k = keys();
    let root = signed_root(&k);
    let c = desk.start("empty", RUST, &root, NOW)?;
    let proof = canonical(&proof(&c, &k[3..5])?)?;
    let path = desk.inputs.join("submission");
    fs::write(&path, &proof)?;
    let ticks = std::cell::Cell::new(0);
    let result = review_at(&desk.dir, head(&c), RUST, Operation::Prove(&path), || {
        ticks.set(ticks.get() + 1);
        if ticks.get() < 3 {
            NOW + 1799
        } else {
            NOW + 1800
        }
    });
    assert!(matches!(result, Err(Error::Expired)));
    assert!(matches!(
        desk.submit(head(&c), RUST, &proof, NOW - 1),
        Err(Error::Replay)
    ));
    assert!(matches!(
        desk.submit(head(&c), RUST, &proof, NOW + 1800),
        Err(Error::Expired)
    ));
    assert!(matches!(
        desk.start(head(&c), RUST, &root, NOW + 1799),
        Err(Error::Conflict)
    ));
    assert!(matches!(
        desk.start(head(&c), RUST, &signed_root(&keys()), NOW + 1800),
        Err(Error::Conflict)
    ));
    let new = desk.start(head(&c), RUST, &root, NOW + 1800)?;
    assert_ne!(c["challenge"]["nonce"], new["challenge"]["nonce"]);
    assert!(matches!(
        desk.submit(head(&new), RUST, &proof, NOW + 1801),
        Err(Error::Signature)
    ));
    Ok(())
}

#[cfg(unix)]
#[test]
fn review_status_can_resume_with_a_passive_copy_of_the_writer() -> Test {
    let desk = Desk::new()?;
    let challenge = desk.start("empty", RUST, &signed_root(&keys()), NOW)?;
    let status = || desk.run(head(&challenge), RUST, Operation::Status, NOW);
    let before = discovery_tests::capture(&desk.dir)?;
    let expected = status()?;
    let path = desk.dir.join("review.lock");
    let writer = local::exclusive_lock(&path)?;
    assert!(matches!(status(), Err(Error::Busy)));
    assert_eq!(
        local::lock_tests::with_passive_copy(&path, writer, status)?,
        expected
    );
    assert_eq!(before, discovery_tests::capture(&desk.dir)?);
    Ok(())
}

#[test]
fn concurrent_proofs_have_one_winner_and_a_partial_record_stops_use() -> Test {
    let desk = Desk::new()?;
    let k = keys();
    let c = desk.start("empty", RUST, &signed_root(&k), NOW)?;
    let path = desk.inputs.join("response");
    fs::write(&path, canonical(&proof(&c, &k[3..5])?)?)?;
    let start = std::sync::Barrier::new(2);
    let attempt = || {
        start.wait();
        desk.run(head(&c), RUST, Operation::Prove(&path), NOW)
    };
    let results = std::thread::scope(|scope| {
        let first = scope.spawn(attempt);
        let second = attempt();
        [first.join().expect("worker"), second]
    });
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert!(
        results
            .iter()
            .any(|r| matches!(r, Err(Error::Replay | Error::Busy)))
    );
    let winner = results
        .iter()
        .find_map(|r| r.as_ref().ok())
        .ok_or("no proof")?;
    let current = head(winner);
    let status = || desk.run(current, RUST, Operation::Status, NOW);
    assert_eq!(status()?["status"], "verified");
    let last = desk.dir.join("0002.json");
    let saved = fs::read(&last)?;
    fs::remove_file(&last)?;
    assert!(matches!(status(), Err(Error::Replay)));
    fs::write(&last, &saved[..saved.len() / 2])?;
    assert!(matches!(status(), Err(Error::Profile)));
    fs::write(&last, &saved)?;
    let decision = Operation::Grant {
        expires_at: NOW + 60,
        evidence: &digest(b"grant"),
    };
    let approved = desk.run(current, RUST, decision, NOW)?;
    assert_eq!(approved["status"], "granted");
    assert!(matches!(
        desk.run(current, RUST, Operation::Revoke(&digest(b"stale")), NOW),
        Err(Error::Replay)
    ));
    let junk = desk.dir.join("0004.json");
    fs::write(&junk, [])?;
    assert!(
        desk.run(head(&approved), RUST, Operation::Status, NOW)
            .is_err()
    );
    assert!(
        desk.run(
            head(&approved),
            RUST,
            Operation::Revoke(&digest(b"stop")),
            NOW
        )
        .is_err()
    );
    assert_eq!(fs::metadata(junk)?.len(), 0);
    Ok(())
}

#[cfg(unix)]
#[test]
fn reject_links_and_shared_review_directories() -> Test {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let desk = Desk::new()?;
    let data = signed_root(&keys());
    let file = desk.inputs.join("real");
    let link = desk.inputs.join("public");
    fs::write(&file, &data)?;
    symlink(&file, &link)?;
    let pin = digest(&data);
    let challenge = Operation::Challenge {
        root: &link,
        pin: &pin,
    };
    assert!(matches!(
        desk.run("empty", RUST, challenge, NOW),
        Err(Error::Path)
    ));
    fs::remove_file(&link)?;
    fs::hard_link(&file, &link)?;
    assert!(matches!(
        desk.run("empty", RUST, challenge, NOW),
        Err(Error::Path)
    ));
    fs::set_permissions(&desk.dir, fs::Permissions::from_mode(0o755))?;
    assert!(matches!(
        desk.start("empty", RUST, &data, NOW),
        Err(Error::Path)
    ));
    assert!(!desk.dir.join("0001.json").exists());
    Ok(())
}
