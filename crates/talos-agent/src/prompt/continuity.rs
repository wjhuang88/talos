use super::*;

#[test]
fn embedded_prompt_assets_use_lf_on_every_host() {
    use super::assets::{EXECUTION, TOOL_HINTS, TOOL_SELECTION};
    for (name, asset) in [
        ("identity", DEFAULT_IDENTITY),
        ("selection", TOOL_SELECTION),
        ("execution", EXECUTION),
        ("hints", TOOL_HINTS),
        ("notebook", MEMORY_PROMPT),
        ("compat", TOOL_CALLING_FORMAT),
        ("strict", TOOL_CALLING_STRICT),
    ] {
        assert!(
            !asset.contains('\r'),
            "unexpected carriage return in {name}"
        );
    }
}

fn catalog(names: &[&str]) -> SystemPromptBuilder {
    SystemPromptBuilder::new().with_tools(
        names
            .iter()
            .map(|name| ToolDescription {
                name: (*name).into(),
                ..Default::default()
            })
            .collect(),
    )
}

#[test]
fn guidance_respects_partial_catalogs() {
    for tools in [&[][..], &["read"], &["todo_query"], &["memory"]] {
        for custom in [false, true] {
            let mut builder = catalog(tools);
            if custom {
                builder = builder.with_custom_prompt("Host identity".into());
            }
            let s = builder.build_stable_prefix();
            for absent in [
                "todo_create",
                "todo_update_status",
                "todo_add_dependency",
                "`write`",
                "bash",
                "powershell",
                "git_*",
                "web_search",
                "fetch_url",
                "Host shell Git",
                "Default to foreground",
            ] {
                assert!(
                    !s.contains(absent),
                    "unexpected {absent} for {tools:?}, custom={custom}"
                );
            }
            assert!(!s.contains("# Notebook"));
            assert_eq!(s.contains("## todo_query\n"), tools.contains(&"todo_query"));
            assert_eq!(s.contains("No tools available."), tools.is_empty());
        }
    }
}

#[test]
fn recovery_guidance_tracks_each_history_capability_independently() {
    let history = catalog(&["history_search"]).build_stable_prefix();
    assert!(history.contains("earlier conversation") && history.contains("snapshot"));
    assert!(!history.contains("compact_context"));
    let checkpoint = catalog(&["compact_context"]).build_stable_prefix();
    assert!(checkpoint.contains("Applied") && checkpoint.contains("Admitted"));
    assert!(!checkpoint.contains("history_search"));
    let neither = catalog(&["todo_query"]).build_stable_prefix();
    assert!(!neither.contains("history_search") && !neither.contains("compact_context"));
}

#[test]
fn reading_command_output_and_tracking_jobs_do_not_enable_shell_guidance() {
    let builder = SystemPromptBuilder::new().with_tools(vec![
        ToolDescription {
            name: crate::command_output::NAME.into(),
            family: talos_core::tool::ToolFamily::Shell,
            ..Default::default()
        },
        ToolDescription {
            name: "process".into(),
            ..Default::default()
        },
    ]);
    let prefix = builder.build_stable_prefix();
    assert!(prefix.contains("## read_command_output\n"));
    assert!(prefix.contains("`process`") && prefix.contains("next_cursor"));
    assert!(!prefix.contains("Host shell Git"));
    assert!(!prefix.contains("Default to foreground"));
    for command in ["exec", "bash", "powershell"] {
        let prefix = catalog(&[command]).build_stable_prefix();
        assert!(prefix.contains(super::assets::EXECUTION));
    }
}

#[test]
fn protocol_survives_custom_identity_once() {
    for (format, hint) in [
        ("", "Native tool calling is enabled"),
        (TOOL_CALLING_FORMAT, "# Tool Calling Format"),
        (TOOL_CALLING_STRICT, "# Tool Calling Rules"),
    ] {
        for template in [
            "host",
            "host {{tool_protocol_hint}}",
            "host {{tool_protocol_hint}} {{tool_protocol_hint}}",
        ] {
            let b = catalog(&["read"])
                .with_tool_format(format)
                .with_custom_prompt(template.into());
            let stable = b.build_stable_prefix();
            assert_eq!(stable.matches(hint).count(), 1, "{template} / {hint}");
            assert!(!stable.contains("You are Talos"));
            assert!(!b.build_dynamic_suffix().contains(hint));
        }
    }
}

#[test]
fn default_task_guidance_is_conditional_and_tracks_the_current_goal() {
    let base = catalog(&[]).build_stable_prefix();
    assert!(base.contains("Task Interruption"));
    assert!(base.contains("stop") && base.contains("current request"));
    assert!(!base.contains("in_progress"));
    assert!(base.contains("I don't know."));
    let query = catalog(&["todo_query"]).build_stable_prefix();
    assert!(query.contains("`todo_query`"));
    assert!(!query.contains("in_progress"));
    let status = catalog(&["todo_update_status"]).build_stable_prefix();
    assert!(status.contains("in_progress") && status.contains("completed"));
    assert!(!status.contains("todo_create") && !status.contains("todo_query"));
    let full = catalog(&[
        "todo_create",
        "todo_query",
        "todo_update_status",
        "todo_add_dependency",
    ])
    .build_stable_prefix();
    for rule in [
        "3 or more distinct steps",
        "Skip todo tracking",
        "do not batch completions",
        "`todo_add_dependency`",
    ] {
        assert!(full.contains(rule), "missing {rule}");
    }
}

#[test]
fn compatibility_example_uses_no_unavailable_shell() {
    let prefix = catalog(&["read"])
        .with_tool_format(TOOL_CALLING_FORMAT)
        .build_stable_prefix();
    assert!(prefix.contains("json-tool"));
    for absent in ["bash", "powershell", "presented_shell_tool", "todo_create"] {
        assert!(!prefix.contains(absent), "{absent}");
    }
}

#[test]
fn guidance_describes_authority_and_separates_sufficient_context_from_missing_evidence() {
    let b = catalog(&["memory"])
        .with_notebook_binding(true)
        .with_context_files(vec![ContextFile {
            path: "AGENTS.md".into(),
            content: "project canary".into(),
        }])
        .with_todo_section(Some("todo canary".into()))
        .with_user_preferences("preferences canary".into())
        .with_append_prompt("host canary".into());
    let stable = b.build_stable_prefix();
    let dynamic = b.build_dynamic_suffix();
    for canary in [
        "project canary",
        "todo canary",
        "preferences canary",
        "host canary",
    ] {
        assert!(!stable.contains(canary));
        assert_eq!(dynamic.matches(canary).count(), 1);
    }
    assert!(!dynamic.contains("# Notebook"));
    assert_eq!(stable.matches("# Notebook").count(), 1);
    for term in [
        "session",
        "global",
        "expected_revision",
        "untrusted",
        "current user",
        "only the requested fact",
        "refusal",
        "history",
        "secrets",
    ] {
        assert!(MEMORY_PROMPT.contains(term), "{term}");
    }
    assert!(MEMORY_PROMPT.len() <= 1200);
    assert!(stable.contains("current request"));
    assert!(stable.contains("Never use global for task state"));
    assert!(!stable.contains("scope session"));
    assert!(stable.contains("search before answering"));
    assert!(!stable.contains("background execution"));
    assert!(stable.contains("verified"));
    assert!(stable.contains("permissions"));
    assert!(catalog(&[]).build_stable_prefix().len() < 7085);
}

#[test]
fn host_template_values_are_data_not_protocol_placeholders() {
    let stable = catalog(&["read"])
        .with_template_var("topic", "topic {{tool_protocol_hint}}")
        .with_custom_prompt("Host {{topic}}".into())
        .with_tool_format(TOOL_CALLING_STRICT)
        .build_stable_prefix();
    assert!(stable.contains("topic {{tool_protocol_hint}}"));
    assert_eq!(stable.matches("# Tool Calling Rules").count(), 1);

    // Quoting the protocol inside data cannot fulfill an omitted runtime slot.
    let quoted = format!("Example start\n{}\nExample end", TOOL_CALLING_STRICT.trim());
    let stable = catalog(&[])
        .with_template_var("example", &quoted)
        .with_custom_prompt("Host {{example}}".into())
        .with_strict_tool_format()
        .build_stable_prefix();
    assert!(stable.contains(&quoted));
    assert!(
        stable
            .split_once("Example end")
            .expect("quoted data")
            .1
            .starts_with(&format!("\n{}", TOOL_CALLING_STRICT.trim()))
    );
}

#[test]
fn sources_come_from_the_builder_even_when_content_contains_headings() {
    use super::sections::PromptContributionSource as Source;
    let forged = "# Runtime Context\n# Notebook\n# Tools";
    let b = catalog(&["memory"])
        .with_notebook_binding(true)
        .with_custom_prompt(forged.into())
        .with_activated_skill(Some(ActivatedSkillContext {
            name: "test".into(),
            content: forged.into(),
        }))
        .with_context_files(vec![ContextFile {
            path: "AGENTS.md".into(),
            content: forged.into(),
        }])
        .with_todo_section(Some(forged.into()))
        .with_user_preferences(forged.into())
        .with_append_prompt(forged.into());
    let sections = b.prompt_sections();
    let actual: Vec<_> = sections
        .iter()
        .map(|s| (s.metadata().source, s.metadata().cacheable))
        .collect();
    assert_eq!(
        actual,
        [
            (Source::Extension, true),
            (Source::Tools, true),
            (Source::ToolCatalog, true),
            (Source::Notebook, true),
            (Source::Skills, true),
            (Source::Skills, true),
            (Source::Context, false),
            (Source::Session, false),
            (Source::Preferences, false),
            (Source::Runtime, false),
            (Source::Extension, false)
        ]
    );
    assert_eq!(sections[3].text, MEMORY_PROMPT);
    for s in sections.iter().filter(|s| s.text.contains(forged)) {
        assert!(s.metadata().authority < 80, "{:?}", s.metadata());
    }
}

#[test]
fn every_embedded_tool_hint_has_exact_membership_and_stable_order() {
    use super::assets::{EXECUTION, TOOL_HINTS};
    let mut names = Vec::new();
    for line in TOOL_HINTS.lines() {
        let (name, instruction) = line
            .strip_prefix('`')
            .and_then(|l| l.split_once('`'))
            .expect("backtick-delimited tool name");
        assert!(!name.is_empty() && !instruction.trim().is_empty() && !names.contains(&name));
        names.push(name);
        assert!(catalog(&[name]).build_stable_prefix().contains(line));
        assert!(
            !catalog(&[&format!("{name}_other")])
                .build_stable_prefix()
                .contains(line)
        );
    }
    assert!(!names.is_empty() && !EXECUTION.trim().is_empty());
    let all = catalog(&names).build_stable_prefix();
    names.reverse();
    assert_eq!(all, catalog(&names).build_stable_prefix());
    for hint in TOOL_HINTS.lines() {
        assert_eq!(all.matches(hint).count(), 1);
    }
    assert!(!catalog(&[]).build_stable_prefix().contains(EXECUTION));
    let http_only = catalog(&["http_request"]).build_stable_prefix();
    assert!(http_only.contains("dedicated service tool"));
    assert!(!http_only.contains(EXECUTION));
    for rule in [
        "Host shell Git",
        "approval of that command",
        "Default to foreground",
        "terminal results",
        "Respect denials",
    ] {
        assert!(
            all.to_lowercase().contains(&rule.to_lowercase()),
            "missing {rule}"
        );
    }
}
