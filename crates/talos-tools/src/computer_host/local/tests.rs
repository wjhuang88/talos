use super::*;

#[test]
fn malformed_error_or_interruption_stays_pending_after_restart() {
    for text in [
        r#"{"denied":null}"#,
        r#"{"stale_target":null}"#,
        r#""indeterminate""#,
        r#""partial_effect""#,
        r#""denied" "denied""#,
        "null",
        "[]",
        "",
    ] {
        let (_root, dir) = profile::test_home();
        let profile = Profile::lock(dir.as_path()).expect("lock");
        profile.begin().expect("before write");
        assert!(matches!(
            failure_receipt(text, Some(&profile)),
            Failure::PartialEffect | Failure::Indeterminate
        ));
        drop(profile);
        assert!(
            Reconciliation::pending(dir.as_path())
                .expect("lock")
                .is_some()
        );
    }
    let (_root, dir) = profile::test_home();
    let profile = Profile::lock(dir.as_path()).expect("lock");
    profile.begin().expect("before refusal");
    assert_eq!(
        failure_receipt(r#""stale_target""#, Some(&profile)),
        Failure::StaleTarget
    );
    assert!(!profile.pending().expect("confirmed no dispatch"));
}

#[test]
fn reject_malformed_wrong_or_ambiguous_receipts() {
    for text in [
        r#"{"session_opened":"00000000-0000-0000-0000-000000000000"}"#,
        r#"{"completed":{}}"#,
        r#"{"session_opened":"00000000-0000-0000-0000-000000000001","session_opened":"00000000-0000-0000-0000-000000000001"}"#,
    ] {
        assert!(receipt(&Op::OpenSession {}, text).is_err());
    }
    assert!(
        receipt(
            &Op::CloseSession {
                session: uuid::Uuid::new_v4()
            },
            r#"{"completed":[]}"#
        )
        .is_err()
    );
    let id = uuid::Uuid::new_v4();
    let window = serde_json::json!({"session":id,"window":uuid::Uuid::new_v4()});
    let duplicate = serde_json::json!({"windows":[window,window]}).to_string();
    assert!(receipt(&Op::ListWindows { session: id }, &duplicate).is_err());
    assert!(receipt(&Op::Capabilities {}, r#"{"capabilities":["observe"]}"#).is_err());
}
