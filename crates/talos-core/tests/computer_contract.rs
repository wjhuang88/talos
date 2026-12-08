//! Exercise the public executor interface from an external crate.

use talos_core::computer::{
    ComputerCapability, ComputerExecutor, ComputerFailure, ComputerOperation, ComputerRequest,
    ComputerSuccess, ComputerVersion, WindowRef,
};

struct MockDesktop {
    window: WindowRef,
}

#[async_trait::async_trait]
impl ComputerExecutor for MockDesktop {
    async fn execute(&self, request: ComputerRequest) -> Result<ComputerSuccess, ComputerFailure> {
        match request.operation {
            ComputerOperation::Capabilities {} => Ok(ComputerSuccess::Capabilities(vec![
                ComputerCapability::Capabilities,
                ComputerCapability::FocusWindow,
            ])),
            ComputerOperation::FocusWindow(window) if window == self.window => {
                Ok(ComputerSuccess::Completed {})
            }
            ComputerOperation::FocusWindow(_) => Err(ComputerFailure::StaleTarget),
            _ => Err(ComputerFailure::Unsupported),
        }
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
    let focus = |window| ComputerRequest {
        version: ComputerVersion::V1,
        operation: ComputerOperation::FocusWindow(window),
    };
    assert!(matches!(
        executor.execute(focus(window.clone())).await,
        Ok(ComputerSuccess::Completed {})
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
    assert!(executor.execute(request.clone()).await == Ok(success));
    executor.window.window = uuid::Uuid::from_u128(3);
    assert!(executor.execute(request).await == Err(stale));
}
