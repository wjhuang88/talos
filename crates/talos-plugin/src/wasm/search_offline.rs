//! I416: internal observations only. No Search provider or deployable ABI.
use super::super::{WasmRuntime, validate_memory_range};
use super::*;
use wasmparser::{Parser, Payload};

#[path = "../../../../tests/fixtures/search-contract/mod.rs"]
mod contract;

#[path = "search_bridge.rs"]
mod bridge;

const SECOND: Duration = Duration::from_secs(1);
const FUEL: u64 = 100_000;
// A store-local marker proves guest entry even when a trap interrupts fuel accounting.
const BUSY: &str = "i32.const 0 i32.const 42 i32.store8 loop br 0 end unreachable";

fn assert_entered(inv: &mut Invocation) {
    let memory = inv
        .instance
        .get_memory(&mut inv.store, "memory")
        .expect("marker memory");
    assert_eq!(memory.data(&inv.store)[0], 42);
}

fn runtime() -> Arc<WasmRuntime> {
    Arc::new(WasmRuntime::new(FUEL, 1000).expect("test engine"))
}

// A test fixture filter, not a production validator. Invocation itself permits start.
fn fixture(
    runtime: Arc<WasmRuntime>,
    prefix: &str,
    body: &str,
) -> Result<WasmModule, &'static str> {
    let bytes = wat::parse_str(format!(
        r#"(module {prefix}
        (memory (export "memory") 1)
        (func (export "probe") (result i64) {body}))"#
    ))
    .expect("valid fixture text");
    assert!(bytes.len() <= 4096);
    for item in Parser::new(0).parse_all(&bytes) {
        match item.expect("fixture section") {
            Payload::StartSection { .. } => return Err("start"),
            Payload::ImportSection(section) if section.count() != 0 => return Err("imports"),
            _ => {}
        }
    }
    let module = WasmModule::from_bytes(runtime, &bytes).expect("compile fixture");
    if module.module.exports().count() != 2 {
        return Err("exports");
    }
    Ok(module)
}

#[test]
fn reject_before_instantiation() {
    for (prefix, reason) in [
        (
            r#"(import "wasi_snapshot_preview1" "fd_write" (func))"#,
            "imports",
        ),
        (r#"(import "host" "dispatch" (func))"#, "imports"),
        (r#"(func (export "extra"))"#, "exports"),
        ("(func $init unreachable) (start $init)", "start"),
    ] {
        assert_eq!(
            fixture(runtime(), prefix, "i64.const 0").err(),
            Some(reason)
        );
    }
}

fn call(inv: &mut Invocation) -> Result<i64, wasmtime::Error> {
    let probe = inv
        .instance
        .get_typed_func::<(), i64>(&mut inv.store, "probe")
        .expect("typed probe");
    probe.call(&mut inv.store, ())
}

fn copy_reply(inv: &mut Invocation, packed: i64) -> Result<Vec<u8>, &'static str> {
    let len = packed as u32;
    if len > 65 {
        return Err("output");
    }
    let mem = inv
        .instance
        .get_memory(&mut inv.store, "memory")
        .expect("reply memory");
    let range = validate_memory_range((packed as u64 >> 32) as u32, len, mem.data_size(&inv.store))
        .map_err(|_| "range")?;
    Ok(mem.data(&inv.store)[range].to_vec())
}

#[test]
fn replay_local_and_invalid_with_fresh_state() {
    use contract::model::*;
    contract::replay(contract::fake);
    // The stub copies the request header and returns one constant synthetic row.
    // Reusing the instance would hit the dirty byte at 64.
    for (length, mode) in [(25, "normal"), (24, "truncated")] {
        let module = fixture(
            runtime(),
            r#"(data (i32.const 131) "\00\01\01a\11https://ddg.test/")"#,
            &format!(
                "i32.const 64 i32.load8_u if unreachable end
                i32.const 64 i32.const 1 i32.store8
                i32.const 128 i32.const 0 i32.const 3 memory.copy
                i64.const {}",
                (128_u64 << 32) | length
            ),
        )
        .expect("row fixture");
        for id in [1, 2] {
            let mut gate = Gate {
                state: Control::Granted,
                tick: 0,
                remaining: 1,
            };
            let result = Host::default().run(
                &[DEFAULT],
                &mut gate,
                id,
                b"DDG",
                |request| {
                    assert_eq!(request, &[1, 2, id, 3, b'D', b'D', b'G']);
                    let mut inv =
                        Invocation::new(&module, FUEL, SECOND, None).expect("row invocation");
                    let mem = inv
                        .instance
                        .get_memory(&mut inv.store, "memory")
                        .expect("request memory");
                    mem.write(&mut inv.store, 0, request)
                        .expect("write request");
                    let packed = call(&mut inv).expect("return row");
                    let bytes = copy_reply(&mut inv, packed).expect("bounded reply");
                    inv.check_limits().expect("row deadline");
                    assert_eq!(bytes, contract::fake(request, mode));
                    bytes
                },
                |_| {},
            );
            if mode == "normal" {
                assert_eq!(result.expect("accepted row").titles, ["a"]);
            } else {
                assert_eq!(result, Err(Error::Malformed));
            }
        }
    }
}

#[test]
fn bound_copies_and_memory_growth() {
    for (packed, expected) in [
        (66_u64, "output"),
        ((65535 << 32) | 2, "range"),
        ((u32::MAX as u64) << 32 | 1, "range"),
    ] {
        let module = fixture(runtime(), "", &format!("i64.const {packed}")).expect("range fixture");
        let mut inv = Invocation::new(&module, FUEL, SECOND, None).expect("range invocation");
        let result = call(&mut inv).expect("return descriptor");
        assert_eq!(copy_reply(&mut inv, result), Err(expected));
    }
    let pages = crate::language_limits::MAX_MEMORY_BYTES / 65536;
    let module = fixture(
        runtime(),
        "",
        &format!("i32.const {pages} memory.grow i64.extend_i32_s"),
    )
    .expect("growth fixture");
    let mut inv = Invocation::new(&module, FUEL, SECOND, None).expect("growth invocation");
    let error = call(&mut inv).expect_err("growth must fail");
    assert!(format!("{error:#}").contains("grow"), "{error:#}");
    assert_eq!(
        inv.instance
            .get_memory(&mut inv.store, "memory")
            .expect("memory after denial")
            .size(&inv.store),
        1
    );
}

#[test]
fn separate_fuel_and_absolute_deadline() {
    let module = fixture(runtime(), "", BUSY).expect("loop fixture");
    let mut inv = Invocation::new(&module, FUEL, SECOND, None).expect("fuel invocation");
    let error = call(&mut inv).expect_err("finite fuel");
    assert_eq!(
        error.downcast_ref::<wasmtime::Trap>(),
        Some(&wasmtime::Trap::OutOfFuel)
    );
    drop(inv);
    let limit = Duration::from_millis(150);
    let mut inv =
        Invocation::new(&module, 10_000_000_000, limit, None).expect("deadline invocation");
    let error = call(&mut inv).expect_err("deadline interrupt");
    assert!(matches!(
        WasmRequestError::from_guest(error, limit),
        WasmRequestError::Execution(WasmError::Timeout { timeout_ms: 150 })
    ));
    assert_entered(&mut inv);
}

#[test]
fn cancellation_stops_only_its_own_store_and_releases_worker() {
    let rt = runtime();
    let busy = fixture(rt.clone(), "", BUSY).expect("cancellable fixture");
    let other = fixture(rt.clone(), "", "i64.const 42").expect("sibling fixture");
    let baseline = Arc::strong_count(&rt.engine);
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    assert!(matches!(
        Invocation::new(&busy, FUEL, SECOND, Some(&cancelled)),
        Err(WasmRequestError::Cancelled)
    ));
    assert_eq!(Arc::strong_count(&rt.engine), baseline);
    let token = CancellationToken::new();
    let mut sibling = Invocation::new(&other, FUEL, SECOND * 5, None).expect("sibling invocation");
    let fuel = 10_000_000_000;
    let mut inv =
        Invocation::new(&busy, fuel, SECOND * 3, Some(&token)).expect("cancellable invocation");
    let trigger = cancel_on_entry(&mut inv, &rt, token);
    let error = call(&mut inv).expect_err("cancellation interrupt");
    trigger.join().expect("trigger worker");
    assert!(matches!(
        WasmRequestError::from_guest(error, SECOND * 3),
        WasmRequestError::Cancelled
    ));
    assert_entered(&mut inv);
    drop(inv);
    assert_eq!(call(&mut sibling).expect("unaffected sibling"), 42);
    sibling.check_limits().expect("sibling deadline");
    drop(sibling);
    assert_eq!(Arc::strong_count(&rt.engine), baseline);
}

fn cancel_on_entry(
    inv: &mut Invocation,
    rt: &WasmRuntime,
    token: CancellationToken,
) -> thread::JoinHandle<()> {
    // Only the store callback can read the marker safely during execution.
    // Delegate every tick to the original limits and stop manual ticks before cancelling.
    let memory = inv
        .instance
        .get_memory(&mut inv.store, "memory")
        .expect("marker memory");
    let limits = inv.limits.clone();
    let (started, ready) = mpsc::channel();
    let mut notify = Some(started);
    inv.store.epoch_deadline_callback(move |ctx| {
        let decision = limits.on_epoch();
        if decision.is_ok()
            && memory.data(&ctx)[0] == 42
            && let Some(sender) = notify.take()
        {
            let _ = sender.send(());
        }
        decision
    });
    let engine = rt.engine.clone();
    thread::spawn(move || {
        let until = Instant::now() + SECOND * 2;
        loop {
            assert!(Instant::now() < until, "guest entry timed out");
            match ready.recv_timeout(Duration::from_millis(2)) {
                Ok(()) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => engine.increment_epoch(),
                Err(mpsc::RecvTimeoutError::Disconnected) => panic!("guest stopped before entry"),
            }
        }
        token.cancel();
    })
}
