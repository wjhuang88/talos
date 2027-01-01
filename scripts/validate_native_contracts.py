#!/usr/bin/env python3
"""Report native dependency paths and require named SDK and storage passes."""
import argparse
from collections import Counter
import os
from pathlib import Path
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
    "notebook::tests::deletion_before_consent_or_after_a_failed_migration_fences_the_session",
    "notebook::tests::first_enable_and_session_retirement_serialize",
    "notebook::tests::literal_search_cursor_and_output_bounds",
    "notebook::tests::only_user_quotes_can_be_global_and_replay_cannot_revive_them",
    "notebook::tests::historical_versions_are_preserved_and_never_promoted_or_resurrected",
    "notebook::tests::interrupted_classification_retries_without_losing_retirement",
    "notebook::tests::hot_legacy_journal_requires_separate_recovery_before_enable",
    "notebook::tests::full_receipt_book_distinguishes_replay_from_new_mutation",
    "notebook::tests::wal_reader_sees_committed_rows_and_fences_a_second_writer",
    "notebook::tests::separate_process_revocation_and_reenable_invalidates_stale_grant",
)


NOTEBOOK = (
    "legacy_read_denial_covers_first_enable_inspect_and_adopt_only",
    "session_cleanup_survives_failed_initial_classification_and_keeps_denied_sidecars",
    "notebook_arguments_and_results_are_private_through_interrupt_and_reopen",
    "deleting_a_returned_fork_retires_only_the_child_in_both_store_layouts",
    "scheduled_followup_is_never_original_user_evidence",
    "ordinary_external_profile_checks_file_denials_again_after_interactive_approval",
    "sdk_notebook_shared_scenario",
    "stale_user_approval_cannot_reopen_model_access",
    "sdk_reopen_retirement_and_replacement_identity",
    "owner_content_is_model_only_and_untrusted_results_cannot_authorize_writes",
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
    label = f"Native normal dependencies {package} [{feature or 'default'}]"
    for path in paths.values():
        print(f"{label}: {path}", flush=True)
    if not paths:
        print(f"{label}: no rusqlite or libsqlite3-sys node observed", flush=True)


STORAGE = {
    "talos_session": SESSION,
    "reopen_parallel_tools": REPLAY,
    "talos_memory": MEMORY,
}
RUNTIME = {"talos_runtime": TESTS + PROFILE, "i421_notebook": NOTEBOOK}
WINDOWS = {
    "i300_native_pull": (
        "cancellation::interrupt_running_pull_closes_hook_descendants_and_preserves_completed_effects",
        "recursion::runtime_auto_pull_updates_initialized_submodule",
        "runtime_git_add_commit_checkout_and_push_use_operation_specific_auto_review",
        "runtime_pull_executes_auto_or_human_fallback_and_preserves_explicit_policy",
    ),
    "git_pull_prepared": (
        "disconnect::hook_writer",
        "disconnect::disconnect_reaps_running_pull_and_preserves_completed_integration",
        "disconnect::transport_error_reaps_running_pull_and_preserves_completed_integration",
        "native_pull_mcp_command_allows_real_fetch_and_denies_or_rejects_replay",
    ),
}
CHECKPOINT = "session::tests::registered_model_checkpoint_discovers_admits_and_applies_through_actor"
AGENT = {"talos_agent": (CHECKPOINT,)}


def require_passes(output, expected):
    """Pair ordered Cargo headers (stderr) and complete parent suites (stdout)."""
    binaries, suites = [], []
    running = None
    results = Counter()
    for raw in output.splitlines():
        line = raw.strip()
        if line.startswith("Doc-tests "):
            binaries.append(None)
        elif line.startswith(("Running unittests ", "Running tests/", "Running tests\\")):
            match = re.fullmatch(
                r"Running (unittests [\w./-]+|tests/[\w./-]+) "
                r"\(.*/([\w-]+)-[a-f0-9]{16}(?:\.exe)?\)", line.replace("\\", "/"),
            )
            if not match:
                raise ValueError("Unrecognized Cargo test header")
            source, binary = match.groups()
            if binary == "supervised_stdio_macos":  # harness = false in talos-mcp
                continue
            if binary in expected:
                path = "unittests src/lib.rs" if binary.startswith("talos_") else f"tests/{binary}.rs"
                if source != path:
                    raise ValueError(f"Unexpected test source for {binary}")
            binaries.append(binary)
        elif running is None:
            if match := re.fullmatch(r"running (\d+) tests?", line):
                running = int(match[1])
        elif match := re.fullmatch(r"test ([\w:]+) \.\.\. (.+)", line):
            results[match.groups()] += 1
        elif line.startswith("test result: "):
            # --nocapture may include child harnesses. A child summary
            # with fewer tests cannot close its parent.
            counts = re.findall(r"(\d+) (?:passed|failed|ignored|measured);", line)
            if counts and sum(map(int, counts)) == running:
                summary = re.match(r"test result: ok\. (\d+) passed; 0 failed;", line)
                suites.append((int(summary[1]) if summary else 0, results))
                results = Counter()
                running = None

    if running is not None or len(binaries) != len(suites):
        raise ValueError("Missing or incomplete Cargo test suite")
    seen = Counter(binaries)
    for binary, names in expected.items():
        if seen[binary] != 1:
            raise ValueError(f"Missing or duplicate test binary: {binary} for {names}")
        total, results = suites[binaries.index(binary)]
        missing = [name for name in names if results[name, "ok"] != 1]
        if missing:
            raise ValueError(f"Missing or duplicate native passes: {binary} {missing}")
        if total < len(names) or any(name in names and status != "ok" for name, status in results):
            raise ValueError(f"Failed or incomplete test suite: {binary}")
        print(f"{binary}: {len(names)}/{len(names)} named contracts passed", flush=True)


def verify(target, expected):
    names = [name for group in expected.values() for name in group]
    result = subprocess.run(
        ["cargo", "test", "--locked", "--color", "never", "-p", *target,
         "--", "--exact", "--format", "pretty", "--color", "never", *names],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace",
    )
    print(result.stdout, end="", flush=True)
    result.check_returncode()
    require_passes(result.stdout, expected)


def main():
    # Redirected Python output on Windows can default to cp1252. Cargo
    # diagnostics include Unicode even when the selected test names do not.
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__)
    sources = parser.add_mutually_exclusive_group()
    sources.add_argument("--windows", type=Path, metavar="WORKSPACE_LOG")
    sources.add_argument("--macos", nargs=2, type=Path, metavar=("WORKSPACE_LOG", "LOCAL_STORAGE_LOG"))
    sources.add_argument("--checkpoint", type=Path, metavar="CHECKPOINT_LOG")
    args = parser.parse_args()
    if args.checkpoint:
        require_passes(args.checkpoint.read_text(encoding="utf-8-sig"), AGENT)
        return
    for package, feature in (
        ("talos-runtime", None),
        ("talos-runtime", "notebook"),
        ("talos-runtime", "local-storage"),
        ("talos-cli", None),
        ("talos-desktop", "desktop-ui"),
    ):
        report_tree(package, feature)

    sdk = ("talos-runtime", "--features", "local-storage")
    if args.macos:
        workspace, local = args.macos
        require_passes(workspace.read_text(encoding="utf-8"), STORAGE | AGENT)
        require_passes(local.read_text(encoding="utf-8"), {"talos_runtime": TESTS + PROFILE})
        verify((*sdk, "--test", "i421_notebook"), {"i421_notebook": NOTEBOOK})
        return
    if args.windows:
        expected = STORAGE | WINDOWS
        if os.environ.get("TALOS_TEST_CHECKPOINT_FIXTURE") == "compact":
            expected.update(AGENT)
        require_passes(args.windows.read_text(encoding="utf-8-sig"), expected)
    else:
        # Linux Desktop and the standalone selector have no workspace transcript.
        verify(("talos-session", "--lib", "--test", "reopen_parallel_tools"),
               {"talos_session": SESSION, "reopen_parallel_tools": REPLAY})
        verify(("talos-memory", "--lib"), {"talos_memory": MEMORY})
    verify((*sdk, "--lib", "--test", "i421_notebook"), RUNTIME)


if __name__ == "__main__":
    main()
