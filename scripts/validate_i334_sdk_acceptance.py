#!/usr/bin/env python3
"""Require actual passing I334/I409 SDK tests, not merely a successful Cargo exit."""
import subprocess
import sys

TESTS = (
    "tests::i409_reopen_preserves_results_without_restoring_grants",
    "tests::i334_sdk_local_profile_preserves_selected_turn_receipts",
    "tests::i334_durable_sdk_binding_preserves_permission_decisions",
    "tests::i334_sdk_durable_shutdown_interrupts_active_turn",
    "tests::i334_sdk_durable_standalone_interrupt",
    "tests::i334_sdk_provider_fault_allows_explicit_recovery",
    "tests::i334_sdk_runtime_lease_fences_execution_until_release",
    "tests::lease_release::custody_spans_ordered_cleanup",
    "tests::lease_release::live_worker_prevents_success_and_early_unlock",
    "tests::e3a_explicit_local_sdk_binding_roundtrips_without_optional_store_open",
)


def main():
    command = [
        "cargo", "test", "--locked", "-p", "talos-runtime",
        "--features", "local-storage", "--lib", "--",
        "--exact", "--format", "pretty", "--color", "never", *TESTS,
    ]
    result = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=False)
    print(result.stdout, end="", flush=True)
    if result.returncode:
        return result.returncode
    lines = result.stdout.splitlines()
    missing = [name for name in TESTS if lines.count(f"test {name} ... ok") != 1]
    if missing:
        print(f"Missing unique passing I334/I409 tests: {missing}", file=sys.stderr)
        return 1
    print(f"I334/I409 named SDK acceptance: {len(TESTS)}/{len(TESTS)} passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
