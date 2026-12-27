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
        ("talos-runtime", "notebook"),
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
        ("I421 notebook storage", ("talos-memory", "--lib"), MEMORY),
        ("I421 notebook host", ("talos-runtime", "--features", "local-storage", "--test", "i421_notebook"), (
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
        )),
    ):
        status = verify(label, target, names)
        if status:
            return status
    return 0


if __name__ == "__main__":
    sys.exit(main())
