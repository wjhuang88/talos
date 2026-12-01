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
