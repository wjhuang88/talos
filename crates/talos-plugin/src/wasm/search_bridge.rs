//! I446. Only locally authored, import-free probes pass through this test bridge.
use super::*;
use wasmtime::{ExternType, ValType};

#[path = "../../../../tests/fixtures/search-contract/adapter/mod.rs"]
mod adapter;
use adapter::{Control, Error, Failure, Gate, Offer};

const OFFER: Offer = Offer {
    enabled: true,
    pin: 17,
    major: 1,
    min: 1,
    max: 3,
    features: 6,
};

#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Signature,
    Instantiate,
    Fuel,
    Deadline,
    Cancelled,
    Growth,
    Trap,
    Range,
    Output,
}

fn signature(module: &WasmModule) -> Result<(), Stop> {
    let compiled = &module.module;
    let Some(ExternType::Memory(memory)) = compiled.get_export("memory") else {
        return Err(Stop::Signature);
    };
    let Some(ExternType::Func(probe)) = compiled.get_export("probe") else {
        return Err(Stop::Signature);
    };
    if compiled.exports().count() != 2
        || memory.is_64()
        || memory.is_shared()
        || memory.minimum() != 1
        || probe.params().len() != 0
        || probe.results().len() != 1
        || !matches!(probe.results().next(), Some(ValType::I64))
    {
        return Err(Stop::Signature);
    }
    Ok(())
}

fn classify(error: WasmRequestError) -> Stop {
    match error {
        WasmRequestError::Cancelled => Stop::Cancelled,
        WasmRequestError::Execution(WasmError::Timeout { .. }) => Stop::Deadline,
        WasmRequestError::Execution(WasmError::Instantiate(_)) => Stop::Instantiate,
        _ => Stop::Trap,
    }
}

struct Probe {
    deadline: Instant,
    token: CancellationToken,
    fuel: u64,
    interrupt: bool,
    attempts: usize,
    calls: usize,
    entries: usize,
}

impl Probe {
    fn new() -> Self {
        Self {
            deadline: Instant::now() + SECOND * 5,
            token: CancellationToken::new(),
            fuel: FUEL,
            interrupt: false,
            attempts: 0,
            calls: 0,
            entries: 0,
        }
    }

    fn live(&self) -> Result<Duration, Stop> {
        if self.token.is_cancelled() {
            return Err(Stop::Cancelled);
        }
        self.deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or(Stop::Deadline)
    }

    fn execute(&mut self, module: &WasmModule, frame: &[u8]) -> Result<Vec<u8>, Stop> {
        signature(module)?;
        let remaining = self.live()?;
        self.attempts += 1;
        let mut inv =
            Invocation::new(module, self.fuel, remaining, Some(&self.token)).map_err(classify)?;
        let mem = inv
            .instance
            .get_memory(&mut inv.store, "memory")
            .ok_or(Stop::Signature)?;
        assert!(frame.len() <= 36);
        mem.write(&mut inv.store, 0, frame)
            .map_err(|_| Stop::Range)?;
        self.live()?;
        let trigger = self
            .interrupt
            .then(|| cancel_on_entry(&mut inv, &module.runtime, self.token.clone()));
        self.calls += 1;
        let result = call(&mut inv);
        if let Some(worker) = trigger {
            worker.join().expect("cancel worker");
        }
        // All bridge probes write 42 on entry. The request major at byte 0 is 1.
        assert_entered(&mut inv);
        self.entries += 1;
        let packed = result.map_err(|error| {
            if error.downcast_ref::<wasmtime::Trap>() == Some(&wasmtime::Trap::OutOfFuel) {
                Stop::Fuel
            } else if format!("{error:#}").contains("grow") {
                assert_eq!(mem.size(&inv.store), 1);
                Stop::Growth
            } else {
                classify(WasmRequestError::from_guest(error, remaining))
            }
        })?;
        inv.check_limits().map_err(classify)?;
        let reply = copy_reply(&mut inv, packed).map_err(|cause| match cause {
            "output" => Stop::Output,
            "range" => Stop::Range,
            _ => unreachable!("unknown copy error"),
        })?;
        drop(inv);
        self.live()?;
        Ok(reply)
    }
}

fn gate() -> Gate {
    Gate {
        state: Control::Granted,
        tick: 0,
    }
}

fn row(rt: Arc<WasmRuntime>, change: &str, length: u64) -> WasmModule {
    fixture(
        rt,
        r#"(data (i32.const 131) "\00\01\01a\11https://ddg.test/")"#,
        &format!(
            "i32.const 64 i32.load8_u if unreachable end
             i32.const 64 i32.const 1 i32.store8
             i32.const 128 i32.const 0 i32.const 3 memory.copy
             i32.const 0 i32.const 42 i32.store8
             {change} i64.const {}",
            (128_u64 << 32) | length
        ),
    )
    .expect("row")
}

#[test]
fn i446_wrong_exports_never_instantiate() {
    for exports in [
        r#"(memory (export "memory") 1) (func (export "probe") (result i32) i32.const 0)"#,
        r#"(memory (export "memory") 1) (func (export "probe") (param i32) (result i64) i64.const 0)"#,
        r#"(global (export "memory") i32 (i32.const 0)) (func (export "probe") (result i64) i64.const 0)"#,
    ] {
        let bytes = wat::parse_str(format!("(module {exports})")).expect("fixture");
        let module = WasmModule::from_bytes(runtime(), &bytes).expect("compile");
        let mut probe = Probe::new();
        assert_eq!(probe.execute(&module, &[]).err(), Some(Stop::Signature));
        assert_eq!((probe.attempts, probe.calls), (0, 0));
    }
}

#[test]
fn i446_before_entry() {
    let module = row(runtime(), "", 25);
    let mut probe = Probe::new();
    let bad = Offer { major: 2, ..OFFER };
    for (offers, state, tick, steps, size, expected) in [
        (
            vec![OFFER, OFFER],
            Control::Granted,
            0,
            1,
            3,
            Error::Conflict,
        ),
        (vec![bad], Control::Granted, 0, 1, 3, Error::Version),
        (vec![OFFER], Control::Denied, 0, 1, 3, Error::Denied),
        (vec![OFFER], Control::Revoked, 0, 1, 3, Error::Revoked),
        (vec![OFFER], Control::Cancelled, 0, 1, 3, Error::Cancelled),
        (vec![OFFER], Control::Granted, 5, 1, 3, Error::Deadline),
        (vec![OFFER], Control::Granted, 0, 0, 3, Error::Budget),
        (vec![OFFER], Control::Fixture, 0, 1, 33, Error::Input),
    ] {
        let mut body = b"DDG".to_vec();
        body.resize(size, b' ');
        let mut host = adapter::Invocation::new(steps);
        let control = adapter::Invocation::new(steps).parse(
            &offers,
            &mut Gate { state, tick },
            7,
            &body,
            |_| panic!("unexpected infallible dispatch"),
            |_| {},
        );
        assert_eq!(control.err(), Some(expected));
        let result = host.try_parse(
            &offers,
            &mut Gate { state, tick },
            7,
            &body,
            |frame| probe.execute(&module, frame),
            |_| {},
        );
        assert_eq!(result.err(), Some(Failure::Host(expected, None)));
        assert_eq!(host.reserved, 0);
    }
    assert_eq!((probe.attempts, probe.calls, probe.entries), (0, 0, 0));
}

#[test]
fn i446_fresh_stores_and_post_call_revocation() {
    let module = row(runtime(), "", 25);
    let mut probe = Probe::new();
    let mut host = adapter::Invocation::new(3);
    let mut live = gate();
    let mut accepted = 0;
    for id in [1, 2, 3] {
        let result = host.try_parse(
            &[OFFER],
            &mut live,
            id,
            b"DDG",
            |frame| {
                assert_eq!(frame, &[1, 2, id, 3, b'D', b'D', b'G']);
                probe.execute(&module, frame)
            },
            |g| {
                if id == 3 {
                    g.state = Control::Revoked;
                }
            },
        );
        if id == 3 {
            assert_eq!(result.err(), Some(Failure::Host(Error::Revoked, None)));
        } else {
            let rows = result.expect("valid synthetic row");
            assert_eq!(rows.minor, 2);
            assert!(rows.titles == ["a"]);
            accepted += 1;
        }
    }
    let stopped = host.try_parse(
        &[OFFER],
        &mut live,
        4,
        b"DDG",
        |frame| probe.execute(&module, frame),
        |_| {},
    );
    assert_eq!(stopped.err(), Some(Failure::Host(Error::Revoked, None)));
    assert_eq!((probe.attempts, probe.calls, probe.entries), (3, 3, 3));
    assert_eq!((host.reserved, accepted), (3, 2));
}

#[test]
fn i446_reject_guest_frames() {
    let rt = runtime();
    for (change, len, expected) in [
        ("", 24, Error::Malformed),
        (
            "i32.const 130 i32.const 6 i32.store8",
            25,
            Error::Correlation,
        ),
        ("i32.const 131 i32.const 2 i32.store8", 4, Error::Operation),
    ] {
        let module = row(rt.clone(), change, len);
        let mut probe = Probe::new();
        let mut host = adapter::Invocation::new(1);
        let result = host.try_parse(
            &[OFFER],
            &mut gate(),
            7,
            b"DDG",
            |frame| probe.execute(&module, frame),
            |_| {},
        );
        assert_eq!(result.err(), Some(Failure::Host(expected, None)));
        assert_eq!(
            host.rejected_operations,
            usize::from(expected == Error::Operation)
        );
        assert_eq!((host.reserved, probe.calls, probe.entries), (1, 1, 1));
    }
}

fn failed_call(module: &WasmModule, probe: &mut Probe, expected: Stop) {
    let baseline = Arc::strong_count(&module.runtime.engine);
    let mut host = adapter::Invocation::new(1);
    let mut run = |id| {
        host.try_parse(
            &[OFFER],
            &mut gate(),
            id,
            b"DDG",
            |frame| probe.execute(module, frame),
            |_| {},
        )
        .err()
    };
    assert_eq!(run(7), Some(Failure::Execution(expected)));
    assert_eq!(run(7), Some(Failure::Host(Error::Replay, None)));
    assert_eq!(run(8), Some(Failure::Host(Error::Budget, None)));
    assert_eq!(host.reserved, 1);
    assert_eq!((probe.attempts, probe.calls, probe.entries), (1, 1, 1));
    assert_eq!(Arc::strong_count(&module.runtime.engine), baseline);
}

#[test]
fn i446_copy_bounds_growth_and_trap() {
    let rt = runtime();
    let pages = crate::language_limits::MAX_MEMORY_BYTES / 65536;
    let grow = format!("i32.const {pages} memory.grow i64.extend_i32_s");
    for (body, expected) in [
        ("i64.const 66", Stop::Output),
        ("i64.const -4294967295", Stop::Range),
        ("unreachable", Stop::Trap),
        (grow.as_str(), Stop::Growth),
    ] {
        let marked = format!("i32.const 0 i32.const 42 i32.store8 {body}");
        let module = fixture(rt.clone(), "", &marked).expect("marked fixture");
        failed_call(&module, &mut Probe::new(), expected);
    }
}

#[test]
fn i446_interruption_and_sibling_cleanup() {
    let rt = runtime();
    let busy = fixture(rt.clone(), "", BUSY).expect("busy");
    let other = fixture(rt.clone(), "", "i64.const 42").expect("sibling");
    let baseline = Arc::strong_count(&rt.engine);
    failed_call(&busy, &mut Probe::new(), Stop::Fuel);
    let mut timed = Probe::new();
    timed.fuel = 10_000_000_000;
    timed.deadline = Instant::now() + Duration::from_millis(150);
    failed_call(&busy, &mut timed, Stop::Deadline);

    let mut sibling = Invocation::new(&other, FUEL, SECOND * 5, None).expect("sibling");
    let mut cancelled = Probe::new();
    cancelled.interrupt = true;
    cancelled.fuel = 10_000_000_000;
    failed_call(&busy, &mut cancelled, Stop::Cancelled);
    assert_eq!(call(&mut sibling).expect("unaffected sibling"), 42);
    sibling.check_limits().expect("sibling deadline");
    drop(sibling);
    assert_eq!(Arc::strong_count(&rt.engine), baseline);
}

#[test]
fn i446_host_stop_preserves_concurrent_trap() {
    let module = fixture(
        runtime(),
        "",
        "i32.const 0 i32.const 42 i32.store8 unreachable",
    )
    .expect("trap");
    let mut probe = Probe::new();
    let result = adapter::Invocation::new(1).try_parse(
        &[OFFER],
        &mut gate(),
        7,
        b"DDG",
        |frame| probe.execute(&module, frame),
        |g| g.state = Control::Cancelled,
    );
    assert_eq!(
        result.err(),
        Some(Failure::Host(Error::Cancelled, Some(Stop::Trap)))
    );
}
