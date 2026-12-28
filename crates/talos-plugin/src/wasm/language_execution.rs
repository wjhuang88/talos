//! Per-invocation sandbox limits and deadline custody (ADR-079).

use super::{WasmError, WasmModule, WasmRequestError};
use crate::language_limits::{MAX_MEMORY_BYTES, MAX_TABLE_ELEMENTS, MAX_TABLES};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;

/// Owns the timer until the store's last use; completion wakes and joins it immediately.
struct DeadlineGuard {
    completed: mpsc::Sender<()>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Drop for DeadlineGuard {
    fn drop(&mut self) {
        let _ = self.completed.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[derive(Clone)]
struct Limits {
    deadline: Instant,
    timeout: Duration,
    cancellation: Option<CancellationToken>,
}

impl Limits {
    fn check(&self) -> Result<(), WasmRequestError> {
        if Instant::now() >= self.deadline {
            return Err(WasmError::Timeout {
                timeout_ms: self.timeout.as_millis().min(u64::MAX as u128) as u64,
            }
            .into());
        }
        if self
            .cancellation
            .as_ref()
            .is_some_and(CancellationToken::is_cancelled)
        {
            return Err(WasmRequestError::Cancelled);
        }
        Ok(())
    }

    fn on_epoch(&self) -> Result<wasmtime::UpdateDeadline, wasmtime::Error> {
        match self.check() {
            Ok(()) => Ok(wasmtime::UpdateDeadline::Continue(1)),
            Err(WasmRequestError::Cancelled) => {
                Err(wasmtime::Error::new(WasmRequestError::Cancelled))
            }
            Err(WasmRequestError::Execution(_)) => {
                Err(wasmtime::Error::msg("provider execution deadline exceeded"))
            }
        }
    }
}

pub(super) struct Invocation {
    pub(super) store: wasmtime::Store<wasmtime::StoreLimits>,
    pub(super) instance: wasmtime::Instance,
    limits: Limits,
    _guard: DeadlineGuard,
}

impl Invocation {
    pub(super) fn new(
        module: &WasmModule,
        fuel: u64,
        timeout: Duration,
        cancellation: Option<&CancellationToken>,
    ) -> Result<Self, WasmRequestError> {
        if module.module.imports().next().is_some() {
            return Err(WasmError::Instantiate(
                "language providers cannot import host functions".into(),
            )
            .into());
        }
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or_else(|| WasmError::Instantiate("provider timeout exceeds clock range".into()))?;
        let engine = &module.runtime.engine;
        let limits = wasmtime::StoreLimitsBuilder::new()
            .memory_size(MAX_MEMORY_BYTES)
            .table_elements(MAX_TABLE_ELEMENTS)
            .instances(1)
            .memories(1)
            .tables(MAX_TABLES)
            .trap_on_grow_failure(true)
            .build();
        let mut store = wasmtime::Store::new(engine, limits);
        store.limiter(|limits| limits);
        store
            .set_fuel(fuel)
            .map_err(|error| WasmError::Instantiate(error.to_string()))?;
        // A tick affects the engine. Each store decides whether its own request should stop.
        let limits = Limits {
            deadline,
            timeout,
            cancellation: cancellation.cloned(),
        };
        let active = limits.clone();
        store.epoch_deadline_callback(move |_| active.on_epoch());
        store.set_epoch_deadline(1);
        let token = cancellation.cloned();
        let (completed, receiver) = mpsc::channel();
        let timer_engine = Arc::clone(engine);
        let worker = thread::Builder::new()
            .name("talos-wasm-deadline".into())
            .spawn(move || {
                // Token-free callers sleep until completion or the original deadline.
                // A cancellable invocation checks only its own token between waits.
                loop {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero()
                        || token.as_ref().is_some_and(CancellationToken::is_cancelled)
                    {
                        break;
                    }
                    let wait = if token.is_some() {
                        remaining.min(Duration::from_millis(2))
                    } else {
                        remaining
                    };
                    if !matches!(
                        receiver.recv_timeout(wait),
                        Err(mpsc::RecvTimeoutError::Timeout)
                    ) {
                        return;
                    }
                }
                // A concurrent callback can apply Continue(1) after the first tick.
                // Keep ticking until the invocation has actually stopped.
                loop {
                    timer_engine.increment_epoch();
                    match receiver.recv_timeout(Duration::from_millis(1)) {
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                        _ => break,
                    }
                }
            })
            .map_err(|error| WasmError::Instantiate(format!("deadline worker: {error}")))?;
        let guard = DeadlineGuard {
            completed,
            worker: Some(worker),
        };
        // The guard and all resource controls exist before a guest start function can execute.
        limits.check()?;
        let instance = wasmtime::Instance::new(&mut store, &module.module, &[])
            .map_err(|error| WasmRequestError::from_guest(error, timeout))?;
        let invocation = Self {
            store,
            instance,
            limits,
            _guard: guard,
        };
        invocation.check_limits()?;
        Ok(invocation)
    }

    pub(super) fn check_limits(&self) -> Result<(), WasmRequestError> {
        self.limits.check()
    }

    pub(super) fn version(&mut self) -> Result<u32, WasmRequestError> {
        self.check_limits()?;
        let version = self
            .instance
            .get_typed_func::<(), i32>(&mut self.store, super::WASM_LANGUAGE_ABI_EXPORT)
            .map_err(|_| WasmError::MissingLanguageProviderExport)?
            .call(&mut self.store, ())
            .map_err(|error| WasmRequestError::from_guest(error, self.limits.timeout))?;
        self.check_limits()?;
        super::validate_abi_version(version as u32)
            .map_err(|error| WasmError::Instantiate(error.into()))?;
        Ok(version as u32)
    }
}

#[cfg(all(test, feature = "archive"))]
#[path = "search_offline.rs"]
mod search_offline;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wasm::{WasmLanguageProvider, WasmRuntime, validate_language_provider_abi};
    use talos_text::wasm_provider::WasmProviderLimits;

    fn module(wat: &str) -> WasmModule {
        WasmModule::from_wat(
            Arc::new(WasmRuntime::new(100_000, 1000).expect("runtime")),
            wat,
        )
        .expect("module")
    }

    fn v2(allocator: &str, run: &str) -> WasmModule {
        module(&format!(
            r#"(module
            (memory (export "memory") 1)
            (func (export "talos_language_abi_version") (result i32) i32.const 2)
            {allocator}
            (func (export "talos_language_run") (param $ptr i32) (param $len i32) (result i64)
                {run}))"#
        ))
    }

    #[test]
    fn allocated_transport_writes_only_the_owned_buffer() {
        let guest = v2(
            r#"(func (export "talos_language_alloc") (param i32) (result i32)
                i32.const 0 i32.const 73 i32.store8 i32.const 1024)"#,
            r#"i32.const 0 i32.load8_u i32.const 73 i32.ne if unreachable end
                local.get $ptr i32.const 1024 i32.ne if unreachable end
                local.get $ptr i64.extend_i32_u i64.const 32 i64.shl
                local.get $len i64.extend_i32_u i64.or"#,
        );
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        provider.validate_module(&guest).expect("admission");
        assert_eq!(
            provider.execute_payload(&guest, b"first").expect("first"),
            b"first"
        );
        assert_eq!(
            provider
                .execute_payload(&guest, b"different")
                .expect("next"),
            b"different"
        );
    }

    #[test]
    fn highlight_rejects_offsets_inside_unicode_characters() {
        let payload = r#"{"Spans":[[0,1,"keyword"]]}"#;
        let packed = (2048u64 << 32) | payload.len() as u64;
        let guest = module(&format!(
            r#"(module
            (memory (export "memory") 1)
            (data (i32.const 2048) "{}")
            (func (export "talos_language_abi_version") (result i32) i32.const 1)
            (func (export "talos_language_run") (param i32 i32) (result i64) i64.const {packed}))"#,
            payload.replace('"', r#"\22"#)
        ));
        let result = WasmLanguageProvider::new(WasmProviderLimits::default())
            .execute_highlight(
                &guest,
                &talos_text::wasm_provider::ProviderRequest {
                    language: "rust".into(),
                    source: "中文".into(),
                },
            )
            .expect("safe fallback");
        assert!(matches!(result, talos_text::HighlightResult::PlainText));
    }

    #[cfg(feature = "code-intelligence")]
    #[test]
    fn optional_definition_distinguishes_null_from_rejection_and_failure() {
        use std::path::Path;
        use talos_text::SymbolProvider;

        let allocator =
            r#"(func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)"#;
        let lookup = |module, limits| {
            let mut guest = crate::wasm::LoadedLanguageProvider {
                language: "go".into(),
                provider: WasmLanguageProvider::new(limits),
                module,
            };
            let path = Path::new("main.go");
            let result =
                guest.try_find_symbol("go", "package main", Path::new(""), path, "missing");
            assert!(
                guest
                    .find_symbol("go", "package main", Path::new(""), path, "missing")
                    .is_none()
            );
            result
        };
        for (payload, miss) in [
            (r#"{"Result":null}"#, true),
            (r#"{"Unavailable":"budget"}"#, false),
            (r#"{"Result":[]}"#, false),
            ("bad response", false),
        ] {
            let packed = (2048u64 << 32) | payload.len() as u64;
            let module = v2(
                &format!(
                    r#"{allocator} (data (i32.const 2048) "{}")"#,
                    payload.replace('"', r#"\22"#)
                ),
                &format!("i64.const {packed}"),
            );
            assert_eq!(
                matches!(lookup(module, Default::default()), Ok(None)),
                miss,
                "{payload}"
            );
        }
        for run in ["unreachable", "(loop br 0) i64.const 0"] {
            let limits = WasmProviderLimits {
                fuel: u64::MAX,
                timeout: Duration::from_millis(20),
                ..Default::default()
            };
            assert!(lookup(v2(allocator, run), limits).is_err());
        }
    }

    #[test]
    fn invalid_allocator_never_retries_legacy_transport() {
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        for allocator in [
            "",
            r#"(func (export "talos_language_alloc") (result i32) i32.const 1024)"#,
            r#"(func (export "talos_language_alloc") (param i32) (result i32) i32.const 0)"#,
            r#"(func (export "talos_language_alloc") (param i32) (result i32) i32.const 65535)"#,
            r#"(func (export "talos_language_alloc") (param i32) (result i32) unreachable)"#,
        ] {
            let guest = v2(allocator, "i64.const 0");
            assert!(
                provider.execute_payload(&guest, b"four").is_err(),
                "{allocator}"
            );
        }
    }

    #[test]
    fn admission_enforces_initial_memory_and_table_limits() {
        for declaration in [
            "(memory 1025)",
            "(table 16385 funcref)",
            "(memory 1) (memory 1)",
        ] {
            let guest = module(&format!(
                r#"(module {declaration}
                (func (export "talos_language_abi_version") (result i32) i32.const 1))"#
            ));
            assert!(
                validate_language_provider_abi(&guest).is_err(),
                "{declaration}"
            );
        }
    }

    #[test]
    fn public_probe_bounds_start_and_version_loops() {
        for body in [
            r#"(func $start (loop $again br $again)) (start $start)
                (func (export "talos_language_abi_version") (result i32) i32.const 1)"#,
            r#"(func (export "talos_language_abi_version") (result i32)
                (loop $again br $again) i32.const 1)"#,
        ] {
            let guest = module(&format!("(module {body})"));
            assert!(validate_language_provider_abi(&guest).is_err());
        }
    }

    #[test]
    fn guest_growth_and_output_are_bounded_before_copy() {
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        let allocator =
            r#"(func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)"#;
        let grow = v2(allocator, "i32.const 1024 memory.grow drop i64.const 0");
        assert!(provider.execute_payload(&grow, b"x").is_err());
        let oversized = v2(allocator, "i64.const 4294967295");
        let error = provider
            .execute_payload(&oversized, b"x")
            .expect_err("oversized");
        assert!(error.to_string().contains("response exceeds limit"));
        assert_eq!(
            provider
                .execute_payload(&v2(allocator, "i64.const 0"), b"x")
                .expect("healthy"),
            b""
        );
    }

    #[test]
    fn another_store_epoch_tick_does_not_cancel_this_invocation() {
        let guest = module(r#"(module (func (export "run") (result i32) i32.const 7))"#);
        let mut invocation =
            Invocation::new(&guest, 1000, Duration::from_secs(30), None).expect("invocation");
        guest.runtime.engine.increment_epoch();
        let function = invocation
            .instance
            .get_typed_func::<(), i32>(&mut invocation.store, "run")
            .expect("run");
        assert_eq!(
            function
                .call(&mut invocation.store, ())
                .expect("not expired"),
            7
        );
        // Drop must wake the timer now, not wait for its thirty-second deadline.
        let before = Instant::now();
        drop(invocation);
        assert!(before.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn cancellation_interrupts_only_the_ready_store_and_joins_its_worker() {
        let guest = module(
            r#"(module
            (func (export "run") (param i32) (result i32)
                local.get 0 if (loop br 0) end i32.const 7))"#,
        );
        let engine = &guest.runtime.engine;
        let baseline = Arc::strong_count(engine);
        let timeout = Duration::from_secs(30);
        let token = CancellationToken::new();
        let peer_token = CancellationToken::new();
        let mut peer = Invocation::new(&guest, 1000, timeout, Some(&peer_token)).expect("peer");
        let mut invocation =
            Invocation::new(&guest, u64::MAX, timeout, Some(&token)).expect("loop");
        let (started, ready) = mpsc::channel();
        let (finished, result) = mpsc::channel();
        let limits = invocation.limits.clone();
        // Enter Wasmtime before signalling readiness. No manual tick follows cancellation.
        let mut notify = Some(started);
        invocation.store.epoch_deadline_callback(move |_| {
            let decision = limits.on_epoch();
            if let Some(entered) = notify.take() {
                let _ = entered.send(());
            }
            decision
        });
        invocation.store.set_epoch_deadline(0);
        let worker = thread::spawn(move || {
            let run = invocation
                .instance
                .get_typed_func::<i32, i32>(&mut invocation.store, "run")
                .expect("run");
            let outcome = run
                .call(&mut invocation.store, 1)
                .map_err(|error| WasmRequestError::from_guest(error, timeout));
            drop(invocation);
            let _ = finished.send(outcome);
        });
        let guard = Duration::from_secs(5);
        let entered = ready.recv_timeout(guard);
        token.cancel();
        let outcome = result.recv_timeout(guard);
        if outcome.is_err() {
            // Unstick a missing worker tick without letting it pass the test.
            engine.increment_epoch();
        }
        worker.join().expect("worker joined");
        assert!(entered.is_ok(), "guest was never ready");
        assert!(
            matches!(outcome, Ok(Err(WasmRequestError::Cancelled))),
            "{outcome:?}"
        );
        assert!(!peer_token.is_cancelled());
        let healthy = peer
            .instance
            .get_typed_func::<i32, i32>(&mut peer.store, "run")
            .expect("peer run");
        assert_eq!(healthy.call(&mut peer.store, 0).expect("survived tick"), 7);
        drop(peer);
        assert_eq!(
            Arc::strong_count(engine),
            baseline,
            "deadline worker retained engine"
        );
    }

    #[test]
    fn cancellation_preserves_completed_errors_and_expired_deadlines() {
        let token = CancellationToken::new();
        let guest = v2(
            r#"(func (export "talos_language_alloc") (param i32) (result i32) unreachable)"#,
            "i64.const 0",
        );
        let provider = WasmLanguageProvider::new(WasmProviderLimits::default());
        let workers = Arc::strong_count(&guest.runtime.engine);
        let error = provider.execute_payload_with_cancellation(&guest, b"x", &token);
        token.cancel();
        assert!(
            matches!(error, Err(WasmRequestError::Execution(WasmError::Trap(_)))),
            "{error:?}"
        );
        assert_eq!(Arc::strong_count(&guest.runtime.engine), workers);
        assert!(matches!(
            provider.execute_payload_with_cancellation(&guest, b"x", &token),
            Err(WasmRequestError::Cancelled)
        ));
        let expired = Limits {
            deadline: Instant::now(),
            timeout: Duration::from_millis(20),
            cancellation: Some(token),
        };
        assert!(matches!(
            WasmRequestError::from_guest(
                expired.on_epoch().err().expect("expired"),
                expired.timeout
            ),
            WasmRequestError::Execution(WasmError::Timeout { timeout_ms: 20 })
        ));
    }

    #[test]
    fn language_deadline_stops_run_without_exhausting_fuel() {
        let allocator =
            r#"(func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)"#;
        let guest = v2(allocator, "(loop $again br $again) i64.const 0");
        let provider = WasmLanguageProvider::new(WasmProviderLimits {
            fuel: u64::MAX,
            timeout: Duration::from_millis(20),
            ..WasmProviderLimits::default()
        });
        assert!(matches!(
            provider.execute_payload(&guest, b"x"),
            Err(WasmError::Timeout { .. })
        ));
    }

    #[test]
    fn deadline_repeats_tick_when_callback_absorbs_the_first_tick() {
        let guest = module(r#"(module (func (export "run") (loop $again br $again)))"#);
        let engine = Arc::clone(&guest.runtime.engine);
        let (completed, result) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut invocation = Invocation::new(&guest, u64::MAX, Duration::from_millis(10), None)
                .expect("invocation");
            let mut continued_once = false;
            // Force the real interleaving's effect: the callback applies Continue(1) AFTER
            // our own deadline tick, so that tick cannot satisfy the new epoch deadline.
            invocation.store.epoch_deadline_callback(move |_| {
                if !continued_once {
                    continued_once = true;
                    Ok(wasmtime::UpdateDeadline::Continue(1))
                } else {
                    Err(wasmtime::Error::msg("test deadline reached"))
                }
            });
            let run = invocation
                .instance
                .get_typed_func::<(), ()>(&mut invocation.store, "run")
                .expect("run");
            let failed = run.call(&mut invocation.store, ()).is_err();
            drop(invocation);
            let _ = completed.send(failed);
        });
        let outcome = result.recv_timeout(Duration::from_secs(5));
        // A regression must fail, not leave the test suite hung with an effectively infinite
        // fuel budget. One rescue tick releases the second callback, then join the worker.
        if outcome.is_err() {
            engine.increment_epoch();
        }
        worker.join().expect("worker joined");
        assert_eq!(outcome, Ok(true), "a single final tick loses the deadline");
    }
}
