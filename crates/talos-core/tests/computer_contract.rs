//! Exercise the public executor interface from an external crate.

use talos_core::computer::{
    ComputerCapability, ComputerExecutor, ComputerFailure, ComputerOperation, ComputerOutput,
    ComputerRequest, ComputerSuccess, WindowRef,
};

struct MockDesktop {
    window: WindowRef,
}

#[async_trait::async_trait]
impl ComputerExecutor for MockDesktop {
    async fn execute(&self, request: ComputerRequest) -> Result<ComputerOutput, ComputerFailure> {
        let result = match request.into_operation() {
            ComputerOperation::Capabilities {} => Ok(ComputerSuccess::Capabilities(vec![
                ComputerCapability::Capabilities,
                ComputerCapability::FocusWindow,
            ])),
            ComputerOperation::FocusWindow(window) if window == self.window => {
                Ok(ComputerSuccess::Completed {})
            }
            ComputerOperation::FocusWindow(_) => Err(ComputerFailure::StaleTarget),
            _ => Err(ComputerFailure::Unsupported),
        }?;
        Ok(ComputerOutput {
            result,
            image: None,
        })
    }
}

#[tokio::test]
async fn injected_executor_distinguishes_success_from_replaced_window() {
    let window = WindowRef {
        session: uuid::Uuid::from_u128(1),
        window: uuid::Uuid::from_u128(2),
    };
    let desktop = MockDesktop {
        window: window.clone(),
    };
    let executor: &dyn ComputerExecutor = &desktop;
    let focus = |window| {
        ComputerRequest::new(ComputerOperation::FocusWindow(window)).expect("bounded SDK request")
    };
    assert!(matches!(
        executor.execute(focus(window.clone())).await,
        Ok(ComputerOutput {
            result: ComputerSuccess::Completed {},
            image: None
        })
    ));
    let replaced = WindowRef {
        window: uuid::Uuid::from_u128(3),
        ..window
    };
    assert!(matches!(
        executor.execute(focus(replaced)).await,
        Err(ComputerFailure::StaleTarget)
    ));
}

#[tokio::test]
async fn versioned_payloads_round_trip_through_an_external_executor() {
    let request_bytes = include_bytes!("fixtures/computer/v1/request.json");
    let success: ComputerSuccess =
        serde_json::from_slice(include_bytes!("fixtures/computer/v1/success.json"))
            .expect("valid success fixture");
    let stale: ComputerFailure =
        serde_json::from_slice(include_bytes!("fixtures/computer/v1/error.json"))
            .expect("valid error fixture");
    let mut executor = MockDesktop {
        window: WindowRef {
            session: uuid::Uuid::from_u128(1),
            window: uuid::Uuid::from_u128(2),
        },
    };
    let request = ComputerRequest::parse(request_bytes).expect("valid request fixture");
    assert!(executor.execute(request.clone()).await.map(|o| o.result) == Ok(success));
    executor.window.window = uuid::Uuid::from_u128(3);
    assert!(executor.execute(request).await.map(|o| o.result) == Err(stale));
}

#[test]
fn rejects_positional_and_ambiguous_nested_objects() {
    let id = "00000000-0000-0000-0000-000000000001";
    let window = format!(r#"{{"session":"{id}","window":"{id}"}}"#);
    let observation = format!(r#"{{"window":{window},"observation":"{id}"}}"#);
    let element = format!(r#"{{"observation":{observation},"element":"{id}"}}"#);
    let operation = format!(r#"{{"invoke_element":{element}}}"#);
    let request = format!(r#"{{"version":"talos.computer.executor/v1","operation":{operation}}}"#);
    assert!(ComputerRequest::parse(request.as_bytes()).is_ok());
    for (field, value) in [
        ("session", format!("\u{22}{id}\u{22}")),
        ("window", window.clone()),
        ("element", format!("\u{22}{id}\u{22}")),
    ] {
        let member = format!(r#""{field}":{value}"#);
        for replacement in [
            format!("{member},{member}"),
            format!(r#"{member},"extra":true"#),
        ] {
            let invalid = request.replacen(&member, &replacement, 1);
            assert_ne!(invalid, request);
            assert!(ComputerRequest::parse(invalid.as_bytes()).is_err());
        }
    }
    for invalid in [
        format!(r#"["talos.computer.executor/v1",{operation}]"#),
        request.replace(&window, &format!(r#"["{id}","{id}"]"#)),
        request.replace(&element, &format!(r#"[{observation},"{id}"]"#)),
    ] {
        assert!(ComputerRequest::parse(invalid.as_bytes()).is_err());
    }
}

#[test]
fn every_v1_operation_round_trips_as_original_bytes() {
    use serde_json::json;
    let id = uuid::Uuid::from_u128(17);
    let window = json!({"session":id,"window":id});
    let observation = json!({"window":window,"observation":id});
    let element = json!({"observation":observation,"element":id});
    let pixel = json!({"pixel":{"observation":observation,"x":1,"y":2}});
    for operation in [
        json!({"capabilities":{}}),
        json!({"open_session":{}}),
        json!({"close_session":{"session":id}}),
        json!({"list_applications":{"session":id}}),
        json!({"list_windows":{"session":id}}),
        json!({"observe":window}),
        json!({"observe_semantic":window}),
        json!({"focus_window":window}),
        json!({"click":{"target":pixel}}),
        json!({"click":{"target":{"element":element}}}),
        json!({"type_text":{"observation":observation,"text":"你好"}}),
        json!({"press_key":{"observation":observation,"key":"enter"}}),
        json!({"scroll":{"target":pixel,"horizontal":-1,"vertical":2}}),
        json!({"invoke_element":element}),
        json!({"set_value":{"target":element,"value":"42"}}),
    ] {
        let value = json!({"version":"talos.computer.executor/v1","operation":operation});
        let bytes = serde_json::to_vec(&value).expect("fixture bytes");
        let request = ComputerRequest::parse(&bytes).expect("valid operation");
        assert_eq!(serde_json::to_value(request).expect("encode"), value);
    }
}

#[tokio::test]
async fn executor_preserves_uncertain_and_unsupported_receipts() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct CountingExecutor(AtomicUsize);
    #[async_trait::async_trait]
    impl ComputerExecutor for CountingExecutor {
        async fn execute(
            &self,
            request: ComputerRequest,
        ) -> Result<ComputerOutput, ComputerFailure> {
            self.0.fetch_add(1, Ordering::SeqCst);
            match request.into_operation() {
                ComputerOperation::OpenSession {} => Err(ComputerFailure::Indeterminate),
                _ => Err(ComputerFailure::Unsupported),
            }
        }
    }
    let backend = CountingExecutor(AtomicUsize::new(0));
    let executor: &dyn ComputerExecutor = &backend;
    for (operation, expected) in [
        (
            ComputerOperation::OpenSession {},
            ComputerFailure::Indeterminate,
        ),
        (
            ComputerOperation::Capabilities {},
            ComputerFailure::Unsupported,
        ),
    ] {
        let before = backend.0.load(Ordering::SeqCst);
        let request = ComputerRequest::new(operation).expect("bounded operation");
        assert_eq!(executor.execute(request).await.err(), Some(expected));
        assert_eq!(backend.0.load(Ordering::SeqCst), before + 1);
    }
}
