# TEST-005-B workspace test inventory

Source revision: 972137e5. Inventory from locked Cargo metadata. Each row lists declared features and test-enabled Cargo targets. Native execution and assertion coverage require separate evidence.

| Workspace package | Manifest | Features | Test-enabled targets |
|---|---|---|---|
| talos-agent | [crates/talos-agent/Cargo.toml](../../crates/talos-agent/Cargo.toml) | None declared | talos_agent, i169_crash_replay, i169_durable_custody, i169_generation_boundary, i169_old_generation_reconcile, i169_request_plan_source, i169_stress, i169_targeted_interrupt, i169_terminal_outcome_recovery, i169_transcript_journal_fault, i177_source_layout, i226_windows_background_lifecycle, i244_public_api_compat, i281_readiness_clock, i293_caller_cancellation_characterization, i293_real_search_caller_boundary |
| talos-cli | [crates/talos-cli/Cargo.toml](../../crates/talos-cli/Cargo.toml) | plugin-acceptance | talos, config_unset, config_unset_finalization, copilot_config, diagnostics_e2e, hooks_e2e, i168_terminal, i169_source_layout, i172_source_layout, i176_source_layout, i255_plugin_e2e, i293_rebuilt_search_router, installed_language_permissions, mcp_client_e2e, mcp_server_e2e, memory_prompt_injection, no_catalog_db_guard, responses_agent, responses_config, rpc_e2e, skill_runtime_e2e, todo_presentation_chain, validation_cancel, validation_workspace |
| talos-config | [crates/talos-config/Cargo.toml](../../crates/talos-config/Cargo.toml) | None declared | talos_config, azure_public_api, catalog_generation, catalog_protocol_snapshot, credentials_default_path, protocol_resolution, protocol_resolution_config |
| talos-conversation | [crates/talos-conversation/Cargo.toml](../../crates/talos-conversation/Cargo.toml) | None declared | talos_conversation, i169_engine_identity, i169_no_delimiter_batch, i175_source_layout |
| talos-core | [crates/talos-core/Cargo.toml](../../crates/talos-core/Cargo.toml) | None declared | talos_core, i179_public_paths, i179_source_layout, i254_capability_contract, i255_provider_ownership |
| talos-dashboard | [crates/talos-dashboard/Cargo.toml](../../crates/talos-dashboard/Cargo.toml) | None declared | talos_dashboard |
| talos-desktop | [crates/talos-desktop/Cargo.toml](../../crates/talos-desktop/Cargo.toml) | default, desktop-ui, visual-test | talos-desktop-mock |
| talos-evolution | [crates/talos-evolution/Cargo.toml](../../crates/talos-evolution/Cargo.toml) | None declared | talos_evolution |
| talos-exploration | [crates/talos-exploration/Cargo.toml](../../crates/talos-exploration/Cargo.toml) | None declared | talos_exploration |
| talos-mcp | [crates/talos-mcp/Cargo.toml](../../crates/talos-mcp/Cargo.toml) | None declared | talos_mcp, git_prepared, git_pull_prepared, i221_permission_contract, mock_stdio_roundtrip, native_exec_auto, native_http_auto, native_mutation_auto, native_save_auto, prepared_replay, process_cleanup, server_handshake, server_permission_deny, subprocess_crash |
| talos-memory | [crates/talos-memory/Cargo.toml](../../crates/talos-memory/Cargo.toml) | None declared | talos_memory |
| talos-models | [crates/talos-models/Cargo.toml](../../crates/talos-models/Cargo.toml) | None declared | talos_models |
| talos-permission | [crates/talos-permission/Cargo.toml](../../crates/talos-permission/Cargo.toml) | None declared | talos_permission, i189_public_api, i219_public_api, i221_public_api, network_authority |
| talos-plugin | [crates/talos-plugin/Cargo.toml](../../crates/talos-plugin/Cargo.toml) | code-intelligence, wasm | talos_plugin, dispatch_order, i255_lifecycle, permission_boundary, timeout_and_panic |
| talos-provider | [crates/talos-provider/Cargo.toml](../../crates/talos-provider/Cargo.toml) | None declared | talos_provider, anthropic_test, azure_catalog_http, azure_chat_http, azure_responses_http, azure_token_http, catalog_endpoint_snapshot, i273_capability_evidence, i273_compat_frames, i273_decision_limits, i273_stream_cancellation, openai_progress_test, openai_responses_http, openai_responses_provider |
| talos-rpc | [crates/talos-rpc/Cargo.toml](../../crates/talos-rpc/Cargo.toml) | None declared | talos_rpc, agent_run_roundtrip, malformed_input, method_not_found |
| talos-runtime | [crates/talos-runtime/Cargo.toml](../../crates/talos-runtime/Cargo.toml) | default, language-provider, local-storage, shared-composition | talos_runtime, i295_browser_host, i300_native_pull, i334_local_host_sdk |
| talos-sandbox | [crates/talos-sandbox/Cargo.toml](../../crates/talos-sandbox/Cargo.toml) | bwrap_installed | talos_sandbox, bubblewrap_workspace |
| talos-session | [crates/talos-session/Cargo.toml](../../crates/talos-session/Cargo.toml) | archive-compress-zstd, default | talos_session, i168_terminal_diagnostic, i169_runtime_identity, i169_session_artifact_cleanup, i169_turn_outcome, i173_source_layout, i178_source_layout, i334_default_custom_startup |
| talos-skill | [crates/talos-skill/Cargo.toml](../../crates/talos-skill/Cargo.toml) | None declared | talos_skill |
| talos-text | [crates/talos-text/Cargo.toml](../../crates/talos-text/Cargo.toml) | code-intelligence, wasm-provider | talos_text, semantics_contract |
| talos-tools | [crates/talos-tools/Cargo.toml](../../crates/talos-tools/Cargo.toml) | code-intelligence, coding, default, document, file-read, file-write, git, image, network, plugin-acceptance, project-management, search, search-integration-test, shell | talos_tools, document_boundaries, i293_registered_search_permission, i293_result_admission_experiment, i293_router_policy_experiment, i294_mwmbl_wire_characterization, i294_purili_wire_characterization, installed_language_plugins, integration_hardening, windows_git_preparation_gate, windows_powershell_acceptance |
| talos-tui | [crates/talos-tui/Cargo.toml](../../crates/talos-tui/Cargo.toml) | plugin-acceptance | talos_tui, i174_source_layout |

## Windows fork receipt and macOS Desktop shutdown

| Test and contract | Reachability and observable effect | Disposition |
|---|---|---|
| talos-session, fork_receipt::tests::append_cannot_exceed_physical_limit_when_logical_records_still_fit (L3). An append crossing the physical transcript bound must return the specific bound error and leave the file digest unchanged. | The fixture verifies both byte inequalities, captures and publishes a near-limit receipt, then calls append_entry. On Windows the append returned a receipt-unavailable error before the expected reason assertion. Consequently the final digest check did not execute. | Confirmed mismatch in attempt 1. Same-head attempt 2 passed. Session owner should distinguish receipt read, integrity and budget errors before changing the fixture. |
| talos-desktop, runtime_host::cancellation_tests::running_shell_shutdown_waits_for_descendant_cleanup (L3). Shutdown must acknowledge cleanup before the harness observes the terminal event. | The descendant writes a readiness marker. After Shutdown, RuntimeHost emitted ShutdownIncomplete before the test could inspect leader and descendant states or absence of the late file. The typed shutdown report holds per-stage outcomes but the Desktop error display exposes only its summary. | Confirmed missing stage detail in the observed failure. Whether any descendant survived is unknown. Desktop/runtime owners should capture the redacted shutdown stages on a native run. |

Both observations are from [#1090 attempt 1](https://github.com/wjhuang88/talos/actions/runs/46601089209/attempts/1).
The [second attempt](https://github.com/wjhuang88/talos/actions/runs/46601089209/attempts/2) passed on the same head.

## Manual review of ranked candidates

The following traces use revision 972137e5. They record source inspection. Execution evidence comes from the linked census and historical fixes.

| Candidate | Contract, reachability and assertion | Disposition and owner |
|---|---|---|
| [E1 actor checkpoint](../../crates/talos-agent/src/session/tests.rs), registered_model_checkpoint_discovers_admits_and_applies_through_actor, L2/L3 | The compact fixture uses 128 filler records and the default uses 8,300. The harness bounds completion with a 30-second watchdog, checks turn success, then requires exactly two Applied terminals with operation IDs 0 and 1. An early refusal fails the turn-success check before those terminal assertions. | Confirmed diagnostic limitation. Agent/Session should report the first refusal alongside turn status. A failure count across revisions cannot establish recurrence of the defect fixed by #1054. |
| [E2 recovered-source binding](../../crates/talos-agent/src/session/tests.rs), cooperative_recovered_sources_bind_long_history_and_refuse_foreign_or_expired, L2/L3 | A paused Tokio clock controls the binding deadline. A single pending poll followed by dropping the future must revoke the old mapping. Expiry, a foreign snapshot and changed content are rejected. After restoring the content and committing a turn the test checks exact durable entry IDs for the prior and newly appended records. | Strong state and identity checks. Retain the native storage fixture. Session owner should distinguish binding refusal from failure to commit when evaluating future observations. |
| [E3 Git auto-review](../../crates/talos-agent/src/tests/git_auto.rs), real_registered_git_mutations_execute_only_after_operation_specific_auto_review, L3 | The result is selected by tool ID. The test checks success against the scenario before inspecting model-call and evidence-check counts, persistent grants and operation-specific repository state. Git discovery failure during the allow scenario therefore preempts later assertions. For push, the side-effect check observes the receiver ref. | Confirmed upstream refusal in CI4657. Route discovery to #919/I324 and keep the fail-closed outcome. The 11 auto-allow-once observations in the census refer to another test. |
| [E5 captured Git attributes](../../crates/talos-tools/src/git_write/gix_preflight_candidate_tests.rs), gix_supplied_target_tree_nested_attributes_respect_git_precedence, L3 | The malformed byte fixture recomputes its blob OID. Independent cases restore coherent entries before removing bytes or adding a traversal source with its matching OID. Assertions match InvalidInput and different reasons for parser, completeness and path checks. | Historical false-green concern addressed for these cases. Keep with Tools/Git. No new mutation run in I343. |
| [E4 provider deadline](../../crates/talos-provider/src/credential_lifecycle/tests.rs), producer_rechecks_deadline_after_completion_clock_sample, L2 | The test pauses the publication sample, advances the clock past the producer deadline while the caller remains eligible, then releases the sample. It checks Deadline, absence of a cached credential, drained producer state and fresh source invocation on retry. | Retain as a controlled race regression under I338. The explicit ordering isolates the late publication from caller expiry. |
| Platform budgets in CI4790 and run 46544339348 on Windows, workflow watchdog | The same macOS checkout exhausted the plugin step twice. That step wraps a suite and does not identify a particular test as the failing oracle. The Windows workspace step runs a different command and has a separate budget. | Workflow owner should compare per-test progress at cutoff. Preserve the step limit and causal uncertainty. See the [attempt-level evidence](TEST-005-A-ci-failure-census.md). |

The [platform matrix](TEST-005-B-platform-coverage.md) maps each manifest to configured
native lanes, conditional exclusions and the observations from #1090.

In the Desktop fixture enabled_auto_allow_once_reports_without_manual_approval,
exercise_auto counts manual prompts, assessments, validated review payloads and tool
results. It also requires the before_tool_call observation. On success it compares
the command output with the canonical workspace. On execution error it accepts a
message containing “sandbox”. Thus the allow scenario can cover permission review
without establishing successful native execution. The error-text check cannot
distinguish a missing sandbox from another sandbox error. This is a suspected
diagnostic weakness for the Desktop owner to evaluate against a typed execution
reason. The earlier 11 failed-job observations do not identify this branch as their
cause. [Fixture](../../crates/talos-desktop/src/runtime_host/auto_tests.rs)

## Disposition and follow-up order

The inventory contains 23 workspace members. Eight named test functions received
manual assertion traces across five members (Agent, Desktop, Session, Tools and
Provider). The other 18 members have target and platform inventories only.
The workflow budget observation is counted separately. These counts describe
sampling coverage; the total number of executed assertions was not measured.

| Diagnostic priority | Finding | Reason and next owner action |
|---|---|---|
| P1 | Desktop shutdown and Windows receipt bound | Native failures preempted cleanup or integrity checks. Desktop/runtime should capture shutdown-stage outcomes. Session should identify the receipt refusal before checking file integrity. |
| P1 | Agent checkpoint and Git review | The terminal assertion hides an earlier rejection, and recurrence is documented. Session/Agent and I324 should isolate admission and discovery diagnostics respectively. |
| P2 | Desktop sandbox text and platform time budgets | The error branch or suite watchdog yields limited causal detail. Desktop and CI owners should identify the execution stage before selecting remediation. |
| Retain | Source binding, provider deadline and coherent Git attributes | State, ordering and reason-specific assertions are reachable in the reviewed source. Existing owners retain these regressions. |
