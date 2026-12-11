#[cfg(any(
    all(target_os = "macos", feature = "macos-ax"),
    all(target_os = "windows", feature = "windows-uia")
))]
mod native_session;
use serde::Deserialize;
use std::io::{self, Read};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use talos_computer_helper::WindowRef as Window;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: String,
    operation: Operation,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Operation {
    ListWindows {
        session: Uuid,
    },
    FocusWindow(Window),
    ObserveSemantic(Window),
    SetValue {
        target: talos_computer_helper::ElementRef,
        value: String,
    },
}

#[derive(Clone, Copy, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum Failure {
    Unsupported,
    StaleTarget,
    PartialEffect,
    Indeterminate,
}

trait Backend {
    fn windows(&mut self, _: Uuid, _: &ExecutionControl<'_>) -> Result<Vec<Window>, Failure> {
        Err(Failure::Unsupported)
    }

    fn observe_semantic(
        &mut self,
        _: Window,
        _: &ExecutionControl<'_>,
    ) -> Result<(talos_computer_helper::ObservationRef, Vec<Uuid>), Failure> {
        Err(Failure::Unsupported)
    }

    fn set_value(
        &mut self,
        _: talos_computer_helper::ElementRef,
        _: &str,
        _: &ExecutionControl<'_>,
    ) -> Result<(), Failure> {
        Err(Failure::Unsupported)
    }

    fn focus(&mut self, target: Window, control: &ExecutionControl<'_>) -> Result<(), Failure>;
}

struct ExecutionControl<'a> {
    cancelled: &'a AtomicBool,
    deadline: Instant,
}

impl ExecutionControl<'_> {
    fn stopped(&self) -> bool {
        self.cancelled.load(Ordering::Acquire) || Instant::now() >= self.deadline
    }
}

struct FixtureDesktop;

impl Backend for FixtureDesktop {
    fn windows(&mut self, session: Uuid, _: &ExecutionControl<'_>) -> Result<Vec<Window>, Failure> {
        if session != Uuid::from_u128(1) {
            return Err(Failure::StaleTarget);
        }
        Ok(vec![Window {
            session,
            window: Uuid::from_u128(2),
        }])
    }

    fn focus(&mut self, target: Window, control: &ExecutionControl<'_>) -> Result<(), Failure> {
        if control.stopped() {
            return Err(Failure::Indeterminate);
        }
        (target.session == Uuid::from_u128(1) && target.window == Uuid::from_u128(2))
            .then_some(())
            .ok_or(Failure::StaleTarget)
    }
}

const LIMIT: usize = 16 * 1024;

fn run(bytes: &[u8], backend: &mut impl Backend) -> Result<String, &'static str> {
    run_with_cancellation(bytes, backend, &AtomicBool::new(false))
}

fn run_with_cancellation(
    bytes: &[u8],
    backend: &mut impl Backend,
    cancelled: &AtomicBool,
) -> Result<String, &'static str> {
    if bytes.len() > LIMIT {
        return Err("oversized request");
    }
    let request: Request = serde_json::from_slice(bytes).map_err(|_| "invalid request")?;
    // Serde also accepts positional arrays for named structs. The wire format requires objects.
    let shape: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| "invalid request")?;
    let payload_path = match request.operation {
        Operation::ObserveSemantic(_) => "/operation/observe_semantic",
        Operation::SetValue { .. } => "/operation/set_value",
        Operation::FocusWindow(_) => "/operation/focus_window",
        Operation::ListWindows { .. } => "/operation/list_windows",
    };
    if !shape
        .pointer(payload_path)
        .is_some_and(serde_json::Value::is_object)
    {
        return Err("invalid request");
    }
    if matches!(request.operation, Operation::SetValue { .. }) {
        for path in [
            "/operation/set_value/target",
            "/operation/set_value/target/observation",
            "/operation/set_value/target/observation/window",
        ] {
            if !shape
                .pointer(path)
                .is_some_and(serde_json::Value::is_object)
            {
                return Err("invalid target");
            }
        }
    }
    if request.version != "talos.computer.executor/v1" {
        return Err("unsupported version");
    }
    let control = ExecutionControl {
        cancelled,
        deadline: Instant::now() + Duration::from_secs(10),
    };
    if control.stopped() {
        return Ok(r#""cancelled_before_effect""#.into());
    }
    match request.operation {
        Operation::ListWindows { session } => match backend.windows(session, &control) {
            Ok(windows) => {
                if windows.len() > 256 || windows.iter().any(|window| window.session != session) {
                    return Err("invalid inventory");
                }
                let receipt = serde_json::json!({ "windows": windows }).to_string();
                if receipt.len() > LIMIT {
                    return Err("oversized inventory");
                }
                Ok(receipt)
            }
            Err(error) => serde_json::to_string(&error).map_err(|_| "invalid receipt"),
        },
        Operation::ObserveSemantic(window) => match backend.observe_semantic(window, &control) {
            Ok((observation, elements)) => {
                if observation.window != window
                    || elements.len() > 256
                    || elements
                        .iter()
                        .collect::<std::collections::HashSet<_>>()
                        .len()
                        != elements.len()
                {
                    return Err("invalid semantic observation");
                }
                Ok(serde_json::json!({"semantic_observed": {"observation": observation, "elements": elements}}).to_string())
            }
            Err(error) => serde_json::to_string(&error).map_err(|_| "invalid receipt"),
        },
        Operation::SetValue { target, value } => {
            match backend.set_value(target, &value, &control) {
                Ok(()) => Ok(r#"{"completed":{}}"#.into()),
                Err(error) => serde_json::to_string(&error).map_err(|_| "invalid receipt"),
            }
        }
        Operation::FocusWindow(target) => match backend.focus(target, &control) {
            Ok(()) => Ok(r#"{"completed":{}}"#.into()),
            Err(failure) => serde_json::to_string(&failure).map_err(|_| "invalid receipt"),
        },
    }
}

#[cfg(any(
    test,
    all(target_os = "macos", feature = "macos-ax"),
    all(target_os = "windows", feature = "windows-uia")
))]
fn serve_session(
    mut input: impl io::BufRead,
    mut output: impl io::Write,
    backend: &mut impl Backend,
) -> Result<(), &'static str> {
    use io::BufRead;
    loop {
        let mut frame = Vec::new();
        let count = (&mut input)
            .take(LIMIT as u64 + 2)
            .read_until(b'\n', &mut frame)
            .map_err(|_| "fixture input failed")?;
        if count == 0 {
            return Ok(());
        }
        if frame.pop() != Some(b'\n') || frame.len() > LIMIT {
            return Err("invalid fixture frame");
        }
        let receipt = run(&frame, backend)?;
        writeln!(output, "{receipt}")
            .and_then(|_| output.flush())
            .map_err(|_| "fixture output failed")?;
        if receipt == r#""indeterminate""# {
            return Ok(());
        }
    }
}

fn main() -> Result<(), &'static str> {
    if let Some(command) = std::env::args().nth(1) {
        #[cfg(any(
            all(target_os = "macos", feature = "macos-ax"),
            all(target_os = "windows", feature = "windows-uia")
        ))]
        if command == "--qualification-session" {
            let args: Vec<_> = std::env::args().skip(2).collect();
            return std::panic::catch_unwind(|| native_session::replay(&args))
                .unwrap_or(Err("native qualification interrupted"));
        }
        let _ = command;
        return Err("unknown helper mode");
    }
    let mut bytes = Vec::new();
    io::stdin()
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "fixture read failed")?;
    println!("{}", run(&bytes, &mut FixtureDesktop)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_uses_the_authorized_session_and_object_payload() {
        let session = Uuid::from_u128(1);
        let request = |payload| {
            serde_json::to_vec(&serde_json::json!({
                "version": "talos.computer.executor/v1", "operation": {"list_windows": payload}
            }))
            .expect("request")
        };
        let valid = request(serde_json::json!({"session":session}));
        let receipt = run(&valid, &mut FixtureDesktop).expect("inventory");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&receipt).expect("JSON"),
            serde_json::json!({"windows":[{"session":session,"window":Uuid::from_u128(2)}]})
        );
        assert!(run(&request(serde_json::json!([session])), &mut FixtureDesktop).is_err());
        assert!(
            run(
                &request(serde_json::json!({"session":session,"title":"unexpected"})),
                &mut FixtureDesktop
            )
            .is_err()
        );
    }

    #[test]
    fn uncertain_receipt_ends_session_before_next_dispatch() {
        struct Uncertain(usize);
        impl Backend for Uncertain {
            fn focus(&mut self, _: Window, _: &ExecutionControl<'_>) -> Result<(), Failure> {
                self.0 += 1;
                Err(Failure::Indeterminate)
            }
        }
        let request = include_str!("../v1/request.json").trim();
        let input = format!("{request}\n{request}\n");
        let mut backend = Uncertain(0);
        let mut output = Vec::new();
        serve_session(input.as_bytes(), &mut output, &mut backend).expect("session receipt");
        assert_eq!(backend.0, 1);
        assert_eq!(output, b"\"indeterminate\"\n");
    }

    struct SemanticFixture {
        observation: talos_computer_helper::ObservationRef,
        elements: Vec<Uuid>,
        writes: Vec<(talos_computer_helper::ElementRef, String)>,
    }

    impl Backend for SemanticFixture {
        fn focus(&mut self, _: Window, _: &ExecutionControl<'_>) -> Result<(), Failure> {
            panic!("unexpected focus")
        }

        fn observe_semantic(
            &mut self,
            _: Window,
            _: &ExecutionControl<'_>,
        ) -> Result<(talos_computer_helper::ObservationRef, Vec<Uuid>), Failure> {
            Ok((self.observation, self.elements.clone()))
        }

        fn set_value(
            &mut self,
            target: talos_computer_helper::ElementRef,
            value: &str,
            _: &ExecutionControl<'_>,
        ) -> Result<(), Failure> {
            self.writes.push((target, value.to_owned()));
            Ok(())
        }
    }

    fn semantic_request(operation: serde_json::Value) -> Vec<u8> {
        serde_json::to_vec(
            &serde_json::json!({"version":"talos.computer.executor/v1","operation":operation}),
        )
        .expect("request")
    }

    fn semantic_fixture() -> SemanticFixture {
        SemanticFixture {
            observation: talos_computer_helper::ObservationRef {
                window: Window {
                    session: Uuid::from_u128(1),
                    window: Uuid::from_u128(2),
                },
                observation: Uuid::from_u128(3),
            },
            elements: vec![Uuid::from_u128(4)],
            writes: Vec::new(),
        }
    }

    #[test]
    fn semantic_observation_and_replacement_round_trip() {
        use serde_json::json;
        let mut backend = semantic_fixture();
        let observation = backend.observation;
        let element = backend.elements[0];
        let request = semantic_request(json!({"observe_semantic": observation.window}));
        let receipt = run(&request, &mut backend).expect("observe");
        let receipt: serde_json::Value = serde_json::from_str(&receipt).expect("JSON receipt");
        assert_eq!(
            receipt,
            json!({"semantic_observed":{"observation":observation,"elements":[element]}})
        );
        let target = talos_computer_helper::ElementRef {
            observation,
            element,
        };
        let request = semantic_request(json!({"set_value":{"target":target,"value":"目标✓"}}));
        assert_eq!(
            run(&request, &mut backend).expect("replace"),
            r#"{"completed":{}}"#
        );
        assert!(backend.writes == [(target, "目标✓".to_owned())]);
    }

    #[test]
    fn positional_semantic_targets_are_rejected_before_dispatch() {
        use serde_json::json;
        let mut backend = semantic_fixture();
        let obs = backend.observation;
        let element = backend.elements[0];
        for target in [
            json!([obs, element]),
            json!({"observation":[obs.window,obs.observation],"element":element}),
            json!({"observation":{"window":[obs.window.session,obs.window.window],"observation":obs.observation},"element":element}),
        ] {
            let request = semantic_request(json!({"set_value":{"target":target,"value":"value"}}));
            assert_eq!(run(&request, &mut backend), Err("invalid target"));
        }
        assert!(backend.writes.is_empty());
    }

    #[test]
    fn semantic_receipt_rejects_wrong_window_and_duplicate_elements() {
        let mut backend = semantic_fixture();
        let request =
            semantic_request(serde_json::json!({"observe_semantic":backend.observation.window}));
        backend.elements.push(backend.elements[0]);
        assert_eq!(
            run(&request, &mut backend),
            Err("invalid semantic observation")
        );
        backend.elements.pop();
        backend.observation.window.window = Uuid::from_u128(5);
        assert_eq!(
            run(&request, &mut backend),
            Err("invalid semantic observation")
        );
    }

    struct RejectDispatch;

    impl Backend for RejectDispatch {
        fn focus(&mut self, _: Window, _: &ExecutionControl<'_>) -> Result<(), Failure> {
            panic!("invalid request reached backend");
        }
    }

    #[test]
    fn interrupted_operations_preserve_receipts_without_replay() {
        struct Interrupted {
            calls: usize,
            failure: Failure,
        }
        impl Backend for Interrupted {
            fn focus(&mut self, _: Window, _: &ExecutionControl<'_>) -> Result<(), Failure> {
                self.calls += 1;
                Err(self.failure)
            }
        }
        for (failure, receipt) in [
            (Failure::PartialEffect, r#""partial_effect""#),
            (Failure::Indeterminate, r#""indeterminate""#),
        ] {
            let mut backend = Interrupted { calls: 0, failure };
            assert_eq!(
                run(include_bytes!("../v1/request.json"), &mut backend).expect("receipt"),
                receipt
            );
            assert_eq!(backend.calls, 1);
        }
    }

    #[test]
    fn cancellation_after_acceptance_releases_waiting_backend() {
        use std::sync::mpsc::sync_channel;
        struct Waiting(std::sync::mpsc::SyncSender<()>);
        impl Backend for Waiting {
            fn focus(&mut self, _: Window, control: &ExecutionControl<'_>) -> Result<(), Failure> {
                self.0.try_send(()).expect("one dispatch");
                while !control.stopped() {
                    std::thread::park_timeout(Duration::from_millis(1));
                }
                Err(Failure::Indeterminate)
            }
        }
        let cancelled = AtomicBool::new(false);
        let (accepted, started) = sync_channel(1);
        let (finished, receipt) = sync_channel(1);
        std::thread::scope(|scope| {
            let cancellation = &cancelled;
            let worker = scope.spawn(move || {
                let result = run_with_cancellation(
                    include_bytes!("../v1/request.json"),
                    &mut Waiting(accepted),
                    cancellation,
                );
                finished.send(result).expect("receipt listener");
            });
            started
                .recv_timeout(Duration::from_secs(5))
                .expect("accepted");
            cancelled.store(true, Ordering::Release);
            assert_eq!(
                receipt
                    .recv_timeout(Duration::from_secs(5))
                    .expect("cancel before fallback deadline")
                    .expect("receipt"),
                r#""indeterminate""#
            );
            worker.join().expect("backend exited");
        });
    }

    #[test]
    fn cancellation_before_dispatch_never_reaches_backend() {
        let receipt = run_with_cancellation(
            include_bytes!("../v1/request.json"),
            &mut RejectDispatch,
            &AtomicBool::new(true),
        )
        .expect("cancellation receipt");
        assert_eq!(receipt, r#""cancelled_before_effect""#);
    }

    #[test]
    fn invalid_requests_are_rejected_before_dispatch() {
        let valid = include_str!("../v1/request.json");
        let shape: serde_json::Value = serde_json::from_str(valid).expect("fixture");
        let target = &shape["operation"]["focus_window"];
        for invalid in [
            serde_json::json!([shape["version"], shape["operation"]]).to_string(),
            serde_json::json!({"version":shape["version"],"operation":{"focus_window":[target["session"],target["window"]]}}).to_string(),
            valid.replace("/v1", "/v2"),
            valid.replace("\"session\":", "\"extra\":1,\"session\":"),
            valid.replace(
                "\"window\":",
                "\"window\":\"00000000-0000-0000-0000-000000000002\",\"window\":",
            ),
            valid.replace("00000000-0000-0000-0000-000000000002", "invalid"),
            format!("{valid}{}", " ".repeat(LIMIT)),
        ] {
            assert_ne!(invalid, valid);
            assert!(run(invalid.as_bytes(), &mut RejectDispatch).is_err());
        }
    }
}
