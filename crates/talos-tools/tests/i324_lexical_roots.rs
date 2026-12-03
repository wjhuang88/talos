//! I324 test-only supplied-input root nomination for the 2.36.1 source model.
//! Neither this model nor any result is writer authentication or Read admission.
//! This integration-test target has no production call site.

#[derive(Clone, Copy)]
enum SourceModel<'a> {
    LegacyFixture { system_prefix: &'a str },
    Unknown,
}

#[derive(Clone, Copy)]
enum Context {
    TopLevel,
    ChildOrTarget,
}

#[derive(Clone, Copy)]
enum EffectiveAttribute<'a> {
    Absent,
    Value(&'a [u8]),
    Unresolved,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Roots {
    system_config: String,
    global_config: [String; 2],
    system_attributes: String,
    global_attributes: String,
}

#[derive(Debug, PartialEq, Eq)]
enum Unsupported {
    Model,
    Context,
    Environment,
    Path,
    Configuration,
}

// Deliberately restricted Windows lexical subset, independent of host OS.
// No canonicalization, case folding, alias resolution or filesystem evidence.
fn absolute(path: &str) -> Result<&str, Unsupported> {
    let bytes = path.as_bytes();
    if bytes.len() > 4096
        || bytes.len() < 3
        || !bytes[0].is_ascii_alphabetic()
        || &bytes[1..3] != b":/"
    {
        return Err(Unsupported::Path);
    }
    if path.len() == 3 {
        return Ok(path);
    }
    for part in path[3..].split('/') {
        let stem = part.split('.').next().unwrap_or_default();
        let upper = stem.trim_end_matches(' ').to_ascii_uppercase();
        let device = matches!(
            upper.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) || ["COM", "LPT"].iter().any(|prefix| {
            upper.strip_prefix(*prefix).is_some_and(|suffix| {
                !suffix.is_empty()
                    && suffix
                        .chars()
                        .all(|c| c.is_ascii_digit() || matches!(c, '¹' | '²' | '³'))
            })
        });
        if part.is_empty()
            || part == "."
            || part == ".."
            || part.ends_with(['.', ' '])
            || device
            || part.chars().any(|c| {
                c.is_control() || matches!(c, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            })
        {
            return Err(Unsupported::Path);
        }
    }
    Ok(path)
}

fn append(root: &str, suffix: &str) -> Result<String, Unsupported> {
    if suffix.is_empty() || suffix.len() > 4096 {
        return Err(Unsupported::Path);
    }
    let path = format!("{}/{}", root.trim_end_matches('/'), suffix);
    absolute(&path)?;
    Ok(path)
}

// A caller supplies the source model and effective config value. In particular,
// Absent is not a claim that a configuration file is absent or that parsing
// every include has completed. Unknown evidence must be Unresolved.
fn nominate(
    model: SourceModel<'_>,
    context: Context,
    frozen_env: &[(&str, &str)],
    attributes: EffectiveAttribute<'_>,
) -> Result<Roots, Unsupported> {
    let SourceModel::LegacyFixture { system_prefix } = model else {
        return Err(Unsupported::Model);
    };
    if !matches!(context, Context::TopLevel) {
        return Err(Unsupported::Context);
    }
    let prefix = absolute(system_prefix)?;
    let mut home = None;
    let mut xdg = None;
    for &(key, value) in frozen_env {
        if key.eq_ignore_ascii_case("HOME") {
            if home.replace(value).is_some() {
                return Err(Unsupported::Environment);
            }
        } else if key.eq_ignore_ascii_case("XDG_CONFIG_HOME") {
            if xdg.replace(value).is_some() {
                return Err(Unsupported::Environment);
            }
        } else if key.to_ascii_uppercase().starts_with("GIT_")
            && !key.eq_ignore_ascii_case("GIT_PAGER")
        {
            // No extension of the production environment allowlist.
            return Err(Unsupported::Environment);
        }
    }
    let home = absolute(home.ok_or(Unsupported::Environment)?)?;
    let xdg = match xdg {
        Some(value) if !value.is_empty() => absolute(value)?.to_owned(),
        _ => append(home, ".config")?,
    };
    // For this source model only: APPDATA does not select these XDG roots.
    // Missing and empty files still need nomination; existence is not sampled.
    let global_attributes = match attributes {
        EffectiveAttribute::Absent => append(&xdg, "git/attributes")?,
        EffectiveAttribute::Unresolved => return Err(Unsupported::Configuration),
        EffectiveAttribute::Value(value) => {
            let value = std::str::from_utf8(value).map_err(|_| Unsupported::Configuration)?;
            if let Some(suffix) = value.strip_prefix("~/") {
                append(home, suffix)?
            } else {
                // Relative paths, other user expansion, prefix macros, and
                // alternate Windows spellings are intentionally unsupported.
                absolute(value)?.to_owned()
            }
        }
    };
    Ok(Roots {
        system_config: append(prefix, "etc/gitconfig")?,
        global_config: [append(&xdg, "git/config")?, append(home, ".gitconfig")?],
        system_attributes: append(prefix, "etc/gitattributes")?,
        global_attributes,
    })
}

const LEGACY: SourceModel<'static> = SourceModel::LegacyFixture {
    system_prefix: "C:/Git 安装",
};
const TOP: Context = Context::TopLevel;
const DEFAULT: EffectiveAttribute<'static> = EffectiveAttribute::Absent;
const ENV: &[(&str, &str)] = &[("HOME", "D:/用户 home")];

#[test]
fn default_roots_have_fixed_order_without_existence_checks() {
    assert_eq!(
        nominate(LEGACY, TOP, ENV, DEFAULT),
        Ok(Roots {
            system_config: "C:/Git 安装/etc/gitconfig".into(),
            global_config: [
                "D:/用户 home/.config/git/config".into(),
                "D:/用户 home/.gitconfig".into(),
            ],
            system_attributes: "C:/Git 安装/etc/gitattributes".into(),
            global_attributes: "D:/用户 home/.config/git/attributes".into(),
        })
    );
}

#[test]
fn explicit_xdg_and_case_insensitive_environment_names() {
    let roots = nominate(
        LEGACY,
        TOP,
        &[("home", "D:/home"), ("xdg_config_home", "E:/XDG path")],
        DEFAULT,
    )
    .expect("lexical roots");
    assert_eq!(
        roots.global_config,
        ["E:/XDG path/git/config", "D:/home/.gitconfig"]
    );
    assert_eq!(roots.global_attributes, "E:/XDG path/git/attributes");
}

#[test]
fn empty_xdg_and_appdata_do_not_change_legacy_roots() {
    assert_eq!(
        nominate(
            LEGACY,
            TOP,
            &[
                ("HOME", "D:/用户 home"),
                ("XDG_CONFIG_HOME", ""),
                ("APPDATA", "E:/app data"),
                ("GIT_PAGER", "cat"),
            ],
            DEFAULT,
        ),
        nominate(LEGACY, TOP, ENV, DEFAULT)
    );
}

#[test]
fn explicit_attribute_values_do_not_change_config_order() {
    let default = nominate(LEGACY, TOP, ENV, DEFAULT).expect("default roots");
    for (value, expected) in [
        ("E:/attrs 规则", "E:/attrs 规则"),
        ("~/attrs 规则", "D:/用户 home/attrs 规则"),
    ] {
        let mut roots = default.clone();
        roots.global_attributes = expected.into();
        assert_eq!(
            nominate(
                LEGACY,
                TOP,
                ENV,
                EffectiveAttribute::Value(value.as_bytes())
            ),
            Ok(roots)
        );
    }
}

#[test]
fn no_profile_or_unsupported_context_is_not_a_root_set() {
    assert_eq!(
        nominate(SourceModel::Unknown, TOP, ENV, DEFAULT),
        Err(Unsupported::Model)
    );
    assert_eq!(
        nominate(LEGACY, Context::ChildOrTarget, ENV, DEFAULT),
        Err(Unsupported::Context)
    );
}

#[test]
fn home_is_required_even_with_xdg_and_duplicate_names_refuse() {
    for env in [
        &[("XDG_CONFIG_HOME", "E:/xdg")][..],
        &[("HOME", "D:/home"), ("home", "D:/home")][..],
        &[
            ("HOME", "D:/home"),
            ("XDG_CONFIG_HOME", "E:/xdg"),
            ("xdg_config_home", "E:/xdg"),
        ][..],
    ] {
        assert_eq!(
            nominate(LEGACY, TOP, env, DEFAULT),
            Err(Unsupported::Environment)
        );
    }
    assert_eq!(
        nominate(LEGACY, TOP, &[("HOME", "")], DEFAULT),
        Err(Unsupported::Path)
    );
}

#[test]
fn override_variables_do_not_acquire_authority() {
    for key in [
        "GIT_CONFIG_GLOBAL",
        "git_config_system",
        "GIT_ATTR_NOSYSTEM",
        "GIT_INSTALL_ROOT",
        "GIT_DIR",
    ] {
        assert_eq!(
            nominate(LEGACY, TOP, &[("HOME", "D:/home"), (key, "")], DEFAULT),
            Err(Unsupported::Environment)
        );
    }
}

#[test]
fn ambiguous_paths_and_unresolved_configuration_refuse() {
    for value in [
        "",
        "relative/attrs",
        "C:attrs",
        "/attrs",
        "//server/share/attrs",
        "C:\\attrs",
        "C:/dir/../attrs",
        "C:/dir//attrs",
        "C:/dir./attrs",
        "C:/NUL.txt",
        "C:/NUL .txt",
        "C:/COM1",
        "C:/bad\nname",
        "~other/attrs",
        "~/",
        "%(prefix)/etc/attrs",
        "~/../attrs",
    ] {
        assert_eq!(
            nominate(
                LEGACY,
                TOP,
                ENV,
                EffectiveAttribute::Value(value.as_bytes())
            ),
            Err(Unsupported::Path),
            "{value:?}"
        );
    }
    assert_eq!(
        nominate(LEGACY, TOP, ENV, EffectiveAttribute::Value(&[0xff])),
        Err(Unsupported::Configuration)
    );
    assert_eq!(
        nominate(LEGACY, TOP, ENV, EffectiveAttribute::Unresolved),
        Err(Unsupported::Configuration)
    );
}

#[test]
fn invalid_system_prefix_and_xdg_refuse_without_fallback() {
    assert_eq!(
        nominate(
            SourceModel::LegacyFixture {
                system_prefix: "//server/share",
            },
            TOP,
            ENV,
            DEFAULT,
        ),
        Err(Unsupported::Path)
    );
    assert_eq!(
        nominate(
            LEGACY,
            TOP,
            &[("HOME", "D:/home"), ("XDG_CONFIG_HOME", "relative")],
            DEFAULT,
        ),
        Err(Unsupported::Path)
    );
}

mod shell {
    use super::{absolute, append};

    #[derive(Clone, Copy)]
    enum ShellProfile {
        LegacyWindowsFixture,
        Unknown,
    }

    #[derive(Debug, PartialEq, Eq)]
    struct Candidates {
        executable: String,
        extensionless: String,
    }

    #[derive(Clone, Copy)]
    enum Observation {
        Missing,
        RegularFile,
        OtherOrUnresolved,
    }

    #[derive(Debug, PartialEq, Eq)]
    enum Unsupported {
        Model,
        EffectivePath,
        Path,
        Budget,
        Evidence,
        Extensionless,
        Fallback,
    }

    // Input is the supplied, already effective Git PATH, not Talos's
    // inherited PATH or an inferred installation root. This fixture subset
    // permits only slash-spelled local drive-absolute directories.
    fn nominate(
        profile: ShellProfile,
        effective_path: Option<&str>,
    ) -> Result<Vec<Candidates>, Unsupported> {
        if !matches!(profile, ShellProfile::LegacyWindowsFixture) {
            return Err(Unsupported::Model);
        }
        let path = effective_path.ok_or(Unsupported::EffectivePath)?;
        if path.len() > 16 * 1024 || path.split(';').count() > 64 {
            return Err(Unsupported::Budget);
        }
        let mut candidates = Vec::new();
        for root in path.split(';').filter(|root| !root.is_empty()) {
            // Git's fixed MAX_PATH byte buffer includes separator, sh.exe,
            // and NUL. Refuse instead of emulating truncation/aliasing.
            if root.len() > 252 {
                return Err(Unsupported::Budget);
            }
            absolute(root).map_err(|_| Unsupported::Path)?;
            if root.len() == 3 {
                return Err(Unsupported::Path);
            }
            candidates.push(Candidates {
                executable: append(root, "sh.exe").map_err(|_| Unsupported::Path)?,
                extensionless: append(root, "sh").map_err(|_| Unsupported::Path)?,
            });
        }
        Ok(candidates)
    }

    // Observations consumed through the first selected executable must
    // match lookup order and spelling; any later suffix is unused. An
    // ordinary file is only a lexical selection, not PE/image identity,
    // a safe shell, or a Read/Execute grant. No probes are performed here.
    fn select<'a>(
        candidates: &'a [Candidates],
        observations: &[(&str, Observation)],
    ) -> Result<&'a str, Unsupported> {
        let mut remaining = observations.iter();
        let mut next = |expected: &str| {
            let (path, state) = remaining.next().ok_or(Unsupported::Evidence)?;
            if *path != expected {
                return Err(Unsupported::Evidence);
            }
            Ok(*state)
        };
        for candidate in candidates {
            match next(&candidate.executable)? {
                Observation::RegularFile => return Ok(&candidate.executable),
                Observation::Missing => {}
                Observation::OtherOrUnresolved => return Err(Unsupported::Evidence),
            }
            match next(&candidate.extensionless)? {
                Observation::Missing => {}
                Observation::RegularFile => return Err(Unsupported::Extensionless),
                Observation::OtherOrUnresolved => return Err(Unsupported::Evidence),
            }
        }
        // Git may try BusyBox here. This subset does not nominate or
        // authorize that executable and never invents an install default.
        Err(Unsupported::Fallback)
    }

    const MODEL: ShellProfile = ShellProfile::LegacyWindowsFixture;

    #[test]
    fn shell_nomination_preserves_effective_path_order_and_empty_segments() {
        let candidates = nominate(MODEL, Some(";C:/Git core/libexec;;D:/工具 bin;"))
            .expect("supplied effective path");
        assert_eq!(
            candidates,
            [
                Candidates {
                    executable: "C:/Git core/libexec/sh.exe".into(),
                    extensionless: "C:/Git core/libexec/sh".into(),
                },
                Candidates {
                    executable: "D:/工具 bin/sh.exe".into(),
                    extensionless: "D:/工具 bin/sh".into(),
                },
            ]
        );
    }

    #[test]
    fn shell_first_executable_wins_only_after_complete_negative_prefix() {
        use Observation::{Missing, RegularFile};
        let candidates = nominate(MODEL, Some("C:/first;D:/second")).expect("fixture candidates");
        assert_eq!(
            select(&candidates, &[("C:/first/sh.exe", RegularFile)]),
            Ok("C:/first/sh.exe")
        );
        assert_eq!(
            select(
                &candidates,
                &[
                    ("C:/first/sh.exe", Missing),
                    ("C:/first/sh", Missing),
                    ("D:/second/sh.exe", RegularFile),
                ],
            ),
            Ok("D:/second/sh.exe")
        );
        assert_eq!(
            select(&candidates, &[("D:/second/sh.exe", RegularFile)]),
            Err(Unsupported::Evidence)
        );
        assert_eq!(
            select(
                &candidates,
                &[
                    ("C:/first/sh.exe", Missing),
                    ("D:/second/sh.exe", RegularFile),
                ],
            ),
            Err(Unsupported::Evidence)
        );
    }

    #[test]
    fn shell_unresolved_or_extensionless_predecessor_never_falls_through() {
        use Observation::{Missing, OtherOrUnresolved, RegularFile};
        let candidates = nominate(MODEL, Some("C:/first;D:/second")).expect("fixture candidates");
        assert_eq!(
            select(&candidates, &[("C:/first/sh.exe", OtherOrUnresolved)]),
            Err(Unsupported::Evidence)
        );
        for (state, expected) in [
            (RegularFile, Unsupported::Extensionless),
            (OtherOrUnresolved, Unsupported::Evidence),
        ] {
            assert_eq!(
                select(
                    &candidates,
                    &[
                        ("C:/first/sh.exe", Missing),
                        ("C:/first/sh", state),
                        ("D:/second/sh.exe", RegularFile),
                    ],
                ),
                Err(expected)
            );
        }
    }

    #[test]
    fn shell_no_direct_match_never_assumes_busybox_or_install_default() {
        use Observation::Missing;
        let candidates = nominate(MODEL, Some("C:/first")).expect("fixture candidates");
        assert_eq!(
            select(
                &candidates,
                &[("C:/first/sh.exe", Missing), ("C:/first/sh", Missing)],
            ),
            Err(Unsupported::Fallback)
        );
        let empty = nominate(MODEL, Some(";;")).expect("empty path segments");
        assert_eq!(select(&empty, &[]), Err(Unsupported::Fallback));
    }

    #[test]
    fn shell_unknown_profile_or_ambiguous_directory_refuses() {
        assert_eq!(
            nominate(ShellProfile::Unknown, Some("C:/Git")),
            Err(Unsupported::Model)
        );
        assert_eq!(nominate(MODEL, None), Err(Unsupported::EffectivePath));
        for path in [
            "relative",
            "C:relative",
            "C:/",
            "C:/Git/",
            "//server/share",
            "C:/Git/../other",
            "C:/Git;relative",
            "C:/NUL",
            "\"C:/Git\"",
            "C:\\Git",
        ] {
            assert_eq!(nominate(MODEL, Some(path)), Err(Unsupported::Path));
        }
    }

    #[test]
    fn shell_candidate_budget_rejects_truncation_and_excess_entries() {
        let limit = format!("C:/{}", "a".repeat(249));
        assert_eq!(
            nominate(MODEL, Some(&limit))
                .expect("252 byte directory")[0]
                .executable
                .len(),
            259
        );
        let beyond = format!("{limit}a");
        assert_eq!(nominate(MODEL, Some(&beyond)), Err(Unsupported::Budget));
        let at_limit = ["C:/Git"; 64].join(";");
        assert_eq!(
            nominate(MODEL, Some(&at_limit)).expect("64 entries").len(),
            64
        );
        let excess = ["C:/Git"; 65].join(";");
        assert_eq!(nominate(MODEL, Some(&excess)), Err(Unsupported::Budget));
        let oversized = "a".repeat(16 * 1024 + 1);
        assert_eq!(nominate(MODEL, Some(&oversized)), Err(Unsupported::Budget));
    }
}
