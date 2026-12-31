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

#[tokio::test]
async fn manual_selection_cannot_supply_an_action_profile() {
    let (_root, home) = profile::test_home();
    let app = Arc::new(LocalApplication::inspect(std::process::id()).expect("same user"));
    for target in [
        ComputerPackageTarget::UnixActions,
        ComputerPackageTarget::WindowsActions,
    ] {
        assert!(matches!(
            LocalComputer::select_application_for(
                &home,
                PathBuf::new(),
                String::new(),
                app.clone(),
                target
            )
            .await,
            Err(SelectionError::Package)
        ));
        assert!(!home.join(".talos/computer").exists());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn action_bus_is_one_local_endpoint() {
    for addr in [
        "unix:path=/run/user/1000/bus",
        "unix:abstract=/tmp/example,guid=0123456789abcdef0123456789abcdef",
    ] {
        assert!(local_action_bus(addr));
    }
    for addr in [
        "unix:",
        "unix:path=relative",
        "unix:abstract=",
        "unix:dir=/tmp",
        "unix:path=/x,guid=",
        "unix:path=/x,abstract=other",
        "unix:path=/x;tcp:host=other",
        "tcp:host=other",
        "unixexec:path=/bin/false",
        "unix:path=/tmp/bus\n",
    ] {
        assert!(!local_action_bus(addr), "{addr:?}");
    }
}
