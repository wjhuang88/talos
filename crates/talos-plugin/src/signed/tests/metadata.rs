use super::*;

#[test]
fn closed_profile_rejects_aliases_duplicates_extensions_and_weak_keys() -> Test {
    let repo = Repo::new()?;
    let root = repo.root_role(1);
    let original = sign(&root, &[&repo.keys[0]]);
    let text = std::str::from_utf8(&original)?;
    for altered in [
        format!("{text}\n"),
        text.replace("\"version\":1", "\"version\":1,\"version\":1"),
        text.replace("\"signed\":", "\"extra\":0,\"signed\":"),
        text.replace("1.0.36", "1.1.0"),
        text.replace("1.0.36", "1.0.x"),
        text.replace("\"root\"", r#""\u0072oot""#),
        text.replace("true", "false"),
        text.replace("T00:00:00Z", "T00:00:00+00:00"),
    ] {
        assert_ne!(altered, text);
        assert!(Envelope::parse(altered.as_bytes(), "root").is_err());
    }
    assert!(Envelope::parse(&vec![b' '; profile::LIMIT + 1], "root").is_err());
    let good_id = key_id(&repo.keys[0]);
    let mut alias = root.clone();
    let fake = "a".repeat(64);
    alias["keys"][&fake] = alias["keys"]
        .as_object_mut()
        .ok_or("keys")?
        .remove(&good_id)
        .ok_or("key")?;
    alias["roles"]["root"]["keyids"] = json!([fake]);
    let mut reused = root.clone();
    reused["roles"]["targets"]["keyids"] = json!([good_id]);
    let mut impossible = root.clone();
    impossible["roles"]["targets"]["threshold"] = json!(2);
    for invalid in [alias, reused, impossible] {
        assert!(matches!(
            Envelope::parse(&sign(&invalid, &[&repo.keys[0]]), "root"),
            Err(Error::Key)
        ));
    }
    let weak = json!({"keytype":"ed25519","scheme":"ed25519","keyval":{"public":"00".repeat(32)}});
    // Disposable 2048-bit public key. No private fixture.
    let rsa = json!({"keytype":"rsa","scheme":"rsassa-pss-sha256","keyval":{"public":"-----BEGIN PUBLIC KEY-----
MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAw8Fi9IVk2Nia6RS3RTb0
htwoc0CDLrhrhOxkc+HS6XEW1UPe0/pSaIjjlQdhsuHGU5P3mjhtbjRKcdlVxUQk
kmyYDj5qX0EepXC1TL6mxv3oOzAWufgJdZ9eoRZLxT6lohCsVYxq6Cj31mxhJNna
VZ0Wct1ck45R0zcqvvAqySGfI8Mapscyu8g7rje+Gbt8evpn7c33dvDrNYMAe88z
WvKaDpi+BJzTPYeUlssQHUNNS8H5WPMpVXp6S8Nf02CrZK+czaP71RdF5HmnC204
8Eq8VFGoQyr6ReuqOIDL7etyb01ghxQxd/ngTd2E4EhakShoVfC48GaHeWAfL19S
HwIDAQAB
-----END PUBLIC KEY-----"}});
    let parsed: profile::Key = serde_json::from_value(rsa.clone())?;
    assert!(matches!(parsed.verifier(&hash(&rsa)), Err(Error::Key)));
    for public in [weak, rsa] {
        let mut changed = root.clone();
        changed["keys"]
            .as_object_mut()
            .ok_or("keys")?
            .remove(&good_id);
        let id = hash(&public);
        changed["keys"][&id] = public;
        changed["roles"]["root"]["keyids"] = json!([id]);
        assert!(matches!(
            Envelope::parse(&sign(&changed, &[&repo.keys[0]]), "root"),
            Err(Error::Key | Error::Profile)
        ));
    }
    let mut duplicated: Value = serde_json::from_slice(&original)?;
    let first = duplicated["signatures"][0].clone();
    duplicated["signatures"]
        .as_array_mut()
        .ok_or("signature array")?
        .push(first);
    assert!(Envelope::parse(&canonical(&duplicated)?, "root").is_err());
    let mut delegated = repo.body("1.targets.json")?;
    delegated["delegations"] = json!({});
    assert!(Envelope::parse(&sign(&delegated, &[&repo.keys[3]]), "targets").is_err());
    let mut big = role("targets", 1);
    let record = &repo.targets[format!("{ID}-{V1}-portable.tbnd")];
    for i in 0..257 {
        big["targets"][format!("x{i}")] = record.clone()
    }
    assert!(Envelope::parse(&sign(&big, &[&repo.keys[3]]), "targets").is_err());
    Ok(())
}

#[test]
fn thresholds_and_independent_rotation_signatures() -> Test {
    let mut repo = Repo::new()?;
    let action = Action::Install(V1);
    let additional = key();
    let mut root = repo.root_role(1);
    let id = key_id(&additional);
    root["keys"][&id] = public(&additional);
    root["roles"]["root"]["keyids"] = json!([key_id(&repo.keys[0]), id]);
    root["roles"]["root"]["threshold"] = json!(2);
    for keys in [vec![&repo.keys[0]], vec![&repo.keys[0], &additional]] {
        let bytes = sign(&root, &keys);
        repo.pin = digest(&bytes);
        repo.write("1.root.json", &bytes)?;
        if keys.len() == 1 {
            assert!(matches!(repo.inspect(action), Err(Error::Signature)))
        } else {
            repo.apply(action)?
        }
    }
    let retired = std::mem::replace(&mut repo.keys[0], key());
    let root = repo.root_role(2);
    for subset in [
        &[&repo.keys[0]][..],
        &[&retired, &additional],
        &[&repo.keys[0], &retired],
    ] {
        repo.write("2.root.json", &sign(&root, subset))?;
        assert!(matches!(
            repo.inspect(action),
            Err(Error::Rotation | Error::Signature)
        ));
    }
    repo.write(
        "2.root.json",
        &sign(&root, &[&retired, &additional, &repo.keys[0]]),
    )?;
    repo.apply(action)?;
    assert_eq!(repo.status()?.eligibility, "eligible");
    let rogue = sign(&repo.root_role(3), &[&retired]);
    repo.write("3.root.json", &rogue)?;
    assert!(repo.inspect(action).is_err());
    Ok(())
}

#[test]
fn wrong_roles_mixed_snapshot_expiration_and_same_version_changes() -> Test {
    let repo = Repo::new()?;
    let action = Action::Install(V1);
    let mut timestamp = repo.body("timestamp.json")?;
    let resigned = |body: &Value| repo.write("timestamp.json", &sign(body, &[&repo.keys[1]]));
    repo.write("timestamp.json", &sign(&timestamp, &[&repo.keys[2]]))?;
    assert!(matches!(repo.inspect(action), Err(Error::Signature)));
    let mut expired = timestamp.clone();
    expired["expires"] = json!(PAST);
    resigned(&expired)?;
    assert!(matches!(repo.apply(action), Err(Error::Expired)));
    assert!(repo.stored("trust.json")?["timestamp"].is_null());
    resigned(&timestamp)?;
    repo.apply(action)?;
    timestamp["expires"] = json!("2098-01-01T00:00:00Z");
    resigned(&timestamp)?;
    assert!(matches!(repo.inspect(action), Err(Error::Replay)));
    repo.chain(2, 2, 2)?;
    let mut snapshot = repo.body("2.snapshot.json")?;
    snapshot["expires"] = json!("2098-02-02T00:00:00Z");
    repo.write("2.snapshot.json", &sign(&snapshot, &[&repo.keys[2]]))?;
    assert!(matches!(repo.apply(action), Err(Error::Integrity)));
    assert_eq!(repo.status()?.eligibility, "incomplete");
    repo.chain(3, 1, 1)?;
    assert!(matches!(repo.inspect(action), Err(Error::Replay)));
    repo.chain(3, 2, 2)?;
    let mut rebound = repo.body("timestamp.json")?;
    rebound["meta"]["snapshot.json"]["length"] = json!(2);
    resigned(&rebound)?;
    assert!(matches!(repo.inspect(action), Err(Error::Replay)));
    repo.chain(3, 2, 2)?;
    fs::remove_file(repo.metadata("2.targets.json"))?;
    assert!(matches!(repo.apply(action), Err(Error::Io(_))));
    repo.chain(4, 3, 1)?;
    assert!(matches!(repo.inspect(action), Err(Error::Replay)));
    repo.chain(4, 3, 2)?;
    repo.apply(action)?;
    repo.chain(5, 3, 2)?;
    repo.apply(action)?;
    let trust = guarded(
        ResolutionLimits::default(),
        || false,
        |g| Trust::load(&repo.base(), ID, g),
    )?
    .ok_or("missing trust")?;
    assert!(matches!(
        trust.cached_index(FUTURE.parse()?),
        Err(Error::Expired)
    ));
    Ok(())
}

#[test]
fn fast_forward_recovery_requires_an_online_key_change() -> Test {
    for rotated in [&[1][..], &[2], &[1, 2]] {
        let mut repo = Repo::new()?;
        let action = Action::Install(V1);
        repo.chain(9_999_999, 9_999_999, 9_999_999)?;
        repo.apply(action)?;
        repo.write("2.root.json", &sign(&repo.root_role(2), &[&repo.keys[0]]))?;
        repo.chain(2, 2, 2)?;
        assert!(matches!(repo.apply(action), Err(Error::Replay)));
        repo.keys[3] = key();
        repo.write("3.root.json", &sign(&repo.root_role(3), &[&repo.keys[0]]))?;
        assert!(matches!(repo.apply(action), Err(Error::Replay)));
        for &index in rotated {
            repo.keys[index] = key()
        }
        repo.write("4.root.json", &sign(&repo.root_role(4), &[&repo.keys[0]]))?;
        assert!(matches!(repo.apply(action), Err(Error::Signature)));
        let saved = repo.stored("trust.json")?;
        assert_eq!(saved["initial"], repo.pin);
        assert_eq!(saved["root"]["signed"]["version"], 4);
        assert!(saved["snapshot"].is_null() && saved["targets"].is_null());
        if rotated.contains(&1) {
            assert!(saved["timestamp"].is_null())
        }
        assert_eq!(repo.status()?.eligibility, "incomplete");
        if !rotated.contains(&1) {
            // The still-authorized timestamp has already committed to old
            // snapshot bytes. Republishing that version must remain forbidden.
            repo.chain(2, 2, 2)?;
            assert!(matches!(repo.inspect(action), Err(Error::Replay)));
        }
        repo.chain(3, 3, 3)?;
        repo.apply(action)?;
        assert_eq!(repo.status()?.eligibility, "eligible");
        repo.chain(1, 1, 1)?;
        assert!(matches!(repo.inspect(action), Err(Error::Replay)));
    }
    Ok(())
}

#[test]
fn bounded_root_advancement_expired_intermediates_and_restart() -> Test {
    let repo = Repo::new()?;
    let action = Action::Install(V1);
    let write = |version| {
        let mut root = repo.root_role(version);
        if version < 34 {
            root["expires"] = json!(PAST)
        }
        repo.write(
            &format!("{version}.root.json"),
            &sign(&root, &[&repo.keys[0]]),
        )
    };
    write(3)?;
    assert!(matches!(repo.inspect(action), Err(Error::Rotation)));
    write(2)?;
    assert!(matches!(repo.inspect(action), Err(Error::Expired)));
    for version in 4..=34 {
        write(version)?;
    }
    assert!(matches!(repo.apply(action), Err(Error::Rotation)));
    assert_eq!(repo.stored("trust.json")?["root"]["signed"]["version"], 33);
    repo.apply(action)?;
    assert_eq!(repo.status()?.eligibility, "eligible");
    fs::remove_file(repo.metadata("12.root.json"))?;
    assert!(matches!(repo.inspect(action), Err(Error::Rotation)));
    repo.write("12.root.json", &sign(&repo.root_role(12), &[&repo.keys[0]]))?;
    assert!(matches!(repo.inspect(action), Err(Error::Replay)));
    write(12)?;
    fs::remove_file(repo.metadata("34.root.json"))?;
    assert!(repo.inspect(action).is_err());
    Ok(())
}

proptest::proptest! {
    #[test]
    fn noncanonical_padding_is_never_signed(padding in "[ \\t\\n]{1,40}") {
        let mut body=role("targets",1);
        body["targets"]=json!({});
        let bytes=sign(&body,&[&key()]);
        let mut padded=padding.into_bytes();
        padded.extend_from_slice(&bytes);
        proptest::prop_assert!(Envelope::parse(&padded,"targets").is_err());
    }
}

#[test]
fn reject_retired_target_schema_and_names_even_when_signed() -> Test {
    for (suffix, schema) in [("zip", 1), ("zip", 2), ("tbnd", 1), ("tbnd", 3)] {
        let mut repo = Repo::new()?;
        let old = format!("{ID}-{V1}-portable.tbnd");
        let mut item = repo
            .targets
            .as_object_mut()
            .ok_or("targets")?
            .remove(&old)
            .ok_or("item")?;
        item["custom"]["schema_version"] = json!(schema);
        repo.targets[format!("{ID}-{V1}-portable.{suffix}")] = item;
        repo.chain(1, 1, 1)?;
        assert!(repo.inspect(Action::Install(V1)).is_err());
        assert!(!repo.root.exists());
    }
    Ok(())
}
