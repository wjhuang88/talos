//! Build facts only. Installed files and live providers have separate diagnostics.

use std::io::{self, Write};

use serde::Serialize;
use talos_plugin::signed::download::DirectLanguage;
use talos_text::KNOWN_LANGUAGES;

#[derive(Serialize)]
struct Report {
    schema_version: u8,
    scope: &'static str,
    operation_semantics: &'static str,
    languages: Vec<Entry>,
}

#[derive(Serialize)]
struct Entry {
    id: &'static str,
    capability: String,
    extensions: &'static [&'static str],
    aliases: &'static [&'static str],
    grammar_available: bool,
    builtin_operations: &'static [&'static str],
    download_id: Option<&'static str>,
}

pub(super) fn run(json: bool) -> anyhow::Result<()> {
    let report = Report {
        schema_version: 1,
        scope: "build",
        operation_semantics: "attempt_only",
        languages: KNOWN_LANGUAGES
            .iter()
            .map(|info| {
                let builtin = info.builtin_support();
                Entry {
                    id: info.id,
                    capability: format!("language.{}", info.id),
                    extensions: info.extensions,
                    aliases: info.aliases,
                    grammar_available: builtin.grammar_available,
                    builtin_operations: builtin.operations,
                    download_id: DirectLanguage::from_name(info.id).map(DirectLanguage::id),
                }
            })
            .collect(),
    };
    let mut out = io::stdout().lock();
    if json {
        serde_json::to_writer_pretty(&mut out, &report)?;
        writeln!(out)?;
    } else {
        print_text(&mut out, &report)?;
    }
    Ok(())
}

fn print_text(out: &mut impl Write, report: &Report) -> io::Result<()> {
    writeln!(out, "Language capabilities in this build")?;
    writeln!(
        out,
        "Download IDs do not indicate installation, trust or activation.\n"
    )?;
    writeln!(
        out,
        "{:<20} {:<15} {:<11} {:<7} Download ID",
        "Capability", "Extensions", "Aliases", "Grammar"
    )?;
    for entry in &report.languages {
        writeln!(
            out,
            "{:<20} {:<15} {:<11} {:<7} {}",
            entry.capability,
            entry.extensions.join(","),
            if entry.aliases.is_empty() {
                "-".to_owned()
            } else {
                entry.aliases.join(",")
            },
            if entry.grammar_available { "yes" } else { "no" },
            entry.download_id.unwrap_or("-"),
        )?;
    }
    if let Some(entry) = report
        .languages
        .iter()
        .find(|entry| entry.grammar_available)
    {
        writeln!(
            out,
            "\nWith a grammar, this build can attempt the following operations"
        )?;
        writeln!(out, "  {}", entry.builtin_operations.join(", "))?;
    }
    writeln!(
        out,
        "Highlighting can fall back to plain text. Syntax matches may be incomplete."
    )
}
