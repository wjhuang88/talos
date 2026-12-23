#!/usr/bin/env python3
"""Report native dependency paths and require named SDK and storage passes."""
import re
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


PROFILE = (
    "local_storage::tests::profile_offers_only_local_implemented_capabilities",
    "local_storage::tests::selecting_defaults_and_read_only_missing_stores_creates_nothing",
    "local_storage::tests::corrupt_existing_stores_preserve_domain_errors_and_bytes",
    "local_storage::tests::profile_and_direct_session_managers_reopen_the_same_record_chain",
)

SESSION = (
    "storage_contracts::tests::existing_log_trait_dispatches_tlog_and_jsonl_writes_and_atomic_replace",
    "storage_contracts::tests::local_pending_trait_enforces_durable_generation_fence",
    "storage_contracts::tests::local_todo_trait_delegates_sqlite_revision_updates_and_dependency_graph",
    "message_scan::tests::final_jsonl_without_newline_is_restored_but_invalid_utf8_and_tlog_header_fail",
    "durable::tests::atomic_turn_is_idempotent_and_redacts_credentials",
    "durable::tests::binding_schema_upgrade_preserves_rows_and_restores_cleanup_triggers",
    "durable::tests::duplicate_or_unknown_terminal_markers_refuse_retry_without_writing",
)

MEMORY = (
    "storage_contracts::tests::local_sqlite_trait_delegates_add_only_provenance_fts_and_graph",
    "storage_contracts::tests::lexical_search_preserves_access_bookkeeping",
)


def report_tree(package, feature):
    """Report one resolved normal path per SQLite package, excluding dev edges."""
    command = [
        "cargo", "tree", "--locked", "--color", "never", "-p", package,
        "--edges", "normal", "--prefix", "depth", "--format", "{p}",
    ]
    if feature:
        command.extend(["--features", feature])
    output = subprocess.check_output(command, text=True, encoding="utf-8")
    stack = []
    paths = {}
    for line in output.splitlines():
        match = re.fullmatch(r"(\d+)\s*([\w-]+) (v\S+).*", line)
        if not match:
            raise ValueError(f"Unexpected cargo tree row for {package}")
        depth, name, version = match.groups()
        depth = int(depth)
        if depth > len(stack) or (depth == 0 and (stack or name != package)):
            raise ValueError(f"Invalid cargo tree hierarchy for {package}")
        stack[depth:] = [f"{name} {version}"]
        if name in {"rusqlite", "libsqlite3-sys"}:
            paths.setdefault((name, version), " -> ".join(stack))
    if not stack:
        raise ValueError(f"Empty cargo tree for {package}")
    label = f"I409 normal dependencies {package} [{feature or 'default'}]"
    for path in paths.values():
        print(f"{label}: {path}", flush=True)
    if not paths:
        print(f"{label}: no rusqlite or libsqlite3-sys node observed", flush=True)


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
    for package, feature in (
        ("talos-runtime", None),
        ("talos-runtime", "local-storage"),
        ("talos-cli", None),
        ("talos-desktop", "desktop-ui"),
    ):
        report_tree(package, feature)
    for label, target, names in (
        ("I334/I409 named SDK acceptance", sdk, TESTS),
        ("I408/I409 parallel replay", replay, REPLAY),
        ("I409 local profile", sdk, PROFILE),
        ("I409 session storage", ("talos-session", "--lib"), SESSION),
        ("I409 memory storage", ("talos-memory", "--lib"), MEMORY),
    ):
        status = verify(label, target, names)
        if status:
            return status
    return 0


if __name__ == "__main__":
    sys.exit(main())
