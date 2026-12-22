#!/usr/bin/env python3
"""Require actual passing I334/I409 SDK tests, not merely a successful Cargo exit."""
import subprocess
import sys

TESTS = (
    "tests::i409_reopen_restores_parallel_results_before_fresh_approval",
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


REPLAY = (
    "both_results_survive_reopening_in_either_argument_length_order",
    "a_malformed_example_in_assistant_text_does_not_hide_the_recorded_batch",
    "parallel_results_pair_once_by_id_across_a_page_boundary",
)


def verify(label, target, names):
    command = [
        "cargo", "test", "--locked", "-p", *target, "--",
        "--exact", "--format", "pretty", "--color", "never", *names,
    ]
    result = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=False)
    print(result.stdout, end="", flush=True)
    if result.returncode:
        return result.returncode
    lines = result.stdout.splitlines()
    missing = [name for name in names if lines.count(f"test {name} ... ok") != 1]
    if missing:
        print(f"Missing unique passing {label} tests: {missing}", file=sys.stderr)
        return 1
    print(f"{label}: {len(names)}/{len(names)} passed")
    return 0


def main():
    sdk = ("talos-runtime", "--features", "local-storage", "--lib")
    replay = ("talos-session", "--test", "reopen_parallel_tools")
    return verify("I334/I409 named SDK acceptance", sdk, TESTS) or verify(
        "I408/I409 parallel replay", replay, REPLAY
    )


if __name__ == "__main__":
    sys.exit(main())
