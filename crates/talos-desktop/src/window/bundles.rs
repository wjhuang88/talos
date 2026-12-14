//! One cancellable, live-only Settings inspection. No I/O in render.

use super::*;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use talos_plugin::signed::discovery::{self, Evidence, Exclusion, Issue, Kind, Report, Row};

#[derive(Clone, PartialEq, Eq)]
struct Request {
    root: Option<PathBuf>,
    host: Option<uuid::Uuid>,
    session: Option<String>,
}

impl Request {
    fn current(live: &LiveTask) -> Self {
        Self {
            root: dirs::home_dir()
                .filter(|dir| dir.is_absolute())
                .map(|dir| dir.join(".talos").join("bundles")),
            host: live.host_generation,
            session: live.session_external_id.clone(),
        }
    }
}

pub(super) struct Inspection {
    request: Request,
    cancel: Arc<AtomicBool>,
    _task: gpui::Task<()>,
    finished: bool,
    report: Option<Report>,
}

impl Inspection {
    fn finish(
        &mut self,
        token: &Arc<AtomicBool>,
        current: Option<Request>,
        elapsed: Duration,
        result: Option<Report>,
    ) {
        if !Arc::ptr_eq(token, &self.cancel) || token.load(Ordering::Acquire) || self.finished {
            return;
        }
        self.finished = true;
        if current.as_ref() == Some(&self.request) && elapsed < Duration::from_secs(30) {
            self.report = result;
        }
    }
}

impl Drop for Inspection {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

impl DesktopWindow {
    pub(super) fn refresh_bundles(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self
            .live
            .as_ref()
            .filter(|l| !l.closing && self.state.page == Page::Presets)
        else {
            return;
        };
        self.bundles = None;
        let request = Request::current(live);
        let root = request.root.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let token = cancel.clone();
        let start = Instant::now();
        let task = cx.spawn(async move |this, cx| {
            let worker = token.clone();
            let result = cx
                .background_spawn(async move {
                    root.map(|root| {
                        discovery::inspect(&root, None, || {
                            worker.load(Ordering::Acquire)
                                || start.elapsed() >= Duration::from_secs(30)
                        })
                    })
                })
                .await;
            let _ = this.update(cx, |window, cx| {
                let Some(scan) = window.bundles.as_mut() else {
                    return;
                };
                let current = window
                    .live
                    .as_ref()
                    .filter(|live| !live.closing && window.state.page == Page::Presets)
                    .map(Request::current);
                scan.finish(&token, current, start.elapsed(), result);
                cx.notify();
            });
        });
        self.bundles = Some(Inspection {
            request,
            cancel,
            _task: task,
            finished: false,
            report: None,
        });
    }

    pub(super) fn bundle_settings(
        &self,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let zh = locale == Locale::Chinese;
        let mut panel = div()
            .id("live-bundles")
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_lg().child(if zh {
                        "本地插件包"
                    } else {
                        "Local bundles"
                    }))
                    .child(self.command(
                        "live-bundles-refresh",
                        if zh { "刷新" } else { "Refresh" },
                        Command::RefreshBundles,
                        cx,
                    )),
            );
        match &self.bundles {
            Some(inspection) if !inspection.finished => {
                panel = panel.child(if zh { "正在检查…" } else { "Checking…" });
            }
            Some(Inspection {
                report: Some(report),
                ..
            }) => {
                if !report.issues.is_empty() {
                    panel = panel.child(
                        div()
                            .text_color(rgb(0x9c431c))
                            .text_sm()
                            .child(issues(report, zh)),
                    );
                }
                for row in &report.rows {
                    let (name, details) = describe(row, zh);
                    panel = panel.child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_shrink_0()
                            .gap_1()
                            .border_t_1()
                            .border_color(rgb(0xd8dee9))
                            .pt_3()
                            .child(name)
                            .child(div().text_sm().text_color(rgb(0x47576b)).child(details)),
                    );
                }
            }
            _ => {
                panel = panel.child(if zh {
                    "无可用检查结果"
                } else {
                    "Inspection unavailable"
                })
            }
        }
        panel
    }
}

fn issues(report: &Report, zh: bool) -> String {
    let mut parts = vec![if zh {
        "检查不完整"
    } else {
        "Incomplete inspection"
    }];
    for issue in &report.issues {
        let pair = match issue {
            Issue::Policy => ("Invalid policy", "策略无效"),
            Issue::Changed => ("Store changed", "目录有变更"),
            Issue::Candidates => ("Too many entries", "目录条目过多"),
            Issue::Rows => ("Too many components", "组件过多"),
            Issue::Sources => ("Too many sources", "来源过多"),
            Issue::Budget => ("Size limit reached", "超出大小限制"),
            Issue::Cancelled => ("Cancelled or timed out", "已取消或超时"),
            Issue::Package => ("Package unavailable", "插件包不可用"),
            Issue::Source => ("Source unavailable", "来源不可用"),
            Issue::Inventory => ("Cannot check store", "无法检查目录"),
            _ => ("Inspection failed", "检查失败"),
        };
        parts.push(if zh { pair.1 } else { pair.0 });
    }
    parts.join(" · ")
}

fn describe(row: &Row, zh: bool) -> (String, String) {
    let local = |en: &'static str, cn: &'static str| if zh { cn } else { en };
    let mut name = row.bundle_id.as_deref().unwrap_or_default().to_owned();
    if let Some(version) = &row.version {
        name.push_str(&format!("  {version}"));
    }
    let mut parts = vec![match row.source {
        Kind::Managed => local("Managed", "托管"),
        Kind::Explicit => local("Explicit", "显式指定"),
        Kind::BuiltIn => local("Built-in", "内置"),
    }];
    if let Some(component) = row.component_id.as_deref()
        && Some(component) != row.bundle_id.as_deref()
    {
        parts.push(component);
    }
    if let Some(carrier) = row.carrier {
        parts.push(carrier)
    }
    parts.push(match row.evidence {
        Evidence::Verified => local("Verified", "已验证"),
        Evidence::Missing => local("Missing", "未安装"),
        Evidence::Incomplete => local("Incomplete", "安装不完整"),
        Evidence::Busy => local("Busy or changed", "正在使用或已变更"),
        Evidence::Invalid => local("Invalid", "校验失败"),
        Evidence::Unsupported => local("Unsupported", "不兼容"),
        Evidence::Expired => local("Expired", "信任已过期"),
        Evidence::Withdrawn => local("Withdrawn", "已撤回"),
        Evidence::Reported => local("Reported", "由应用提供"),
        _ => local("Unknown", "未知"),
    });
    match row.exclusion {
        Some(Exclusion::Removed) => parts.push(local("Marked removed", "已标记移除")),
        Some(Exclusion::Disabled) => parts.push(local("Disabled", "已禁用")),
        None => {}
    }
    if row.conflict == Some(true) {
        parts.push(local("Conflict", "来源冲突"))
    }
    parts.push(match row.eligible {
        Some(true) => local("Eligible", "本地符合条件"),
        Some(false) => local("Ineligible", "本地不符合条件"),
        None => local("Eligibility unknown", "资格未知"),
    });
    parts.push(match row.loaded {
        Some(true) => local("Loaded", "已加载"),
        Some(false) => local("Inactive", "未启用"),
        None => local("Session use unknown", "会话使用状态未知"),
    });
    (name, parts.join(" · "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report() -> Report {
        Report {
            managed_only: true,
            issues: Default::default(),
            rows: vec![Row {
                bundle_id: Some("talos-language-python".into()),
                component_id: Some("talos-language-python".into()),
                version: Some("0.3.0".into()),
                source: Kind::Managed,
                carrier: Some("wasm"),
                evidence: Evidence::Verified,
                exclusion: Some(Exclusion::Disabled),
                eligible: Some(false),
                loaded: None,
                conflict: Some(false),
            }],
        }
    }

    #[test]
    fn late_results_cannot_populate_a_different_view() {
        let request = Request {
            root: Some(PathBuf::from("root-a")),
            host: Some(uuid::Uuid::new_v4()),
            session: Some("first".into()),
        };
        let inspect = || Inspection {
            request: request.clone(),
            cancel: Arc::new(AtomicBool::new(false)),
            _task: gpui::Task::ready(()),
            finished: false,
            report: None,
        };
        for (current, elapsed) in [
            (None, Duration::ZERO),
            (
                Some(Request {
                    root: Some(PathBuf::from("root-b")),
                    ..request.clone()
                }),
                Duration::ZERO,
            ),
            (
                Some(Request {
                    host: None,
                    ..request.clone()
                }),
                Duration::ZERO,
            ),
            (
                Some(Request {
                    session: Some("second".into()),
                    ..request.clone()
                }),
                Duration::ZERO,
            ),
            (Some(request.clone()), Duration::from_secs(30)),
        ] {
            let mut scan = inspect();
            let token = scan.cancel.clone();
            scan.finish(&token, current, elapsed, Some(report()));
            assert!(scan.finished && scan.report.is_none());
        }
        let mut scan = inspect();
        let other = inspect();
        let old = other.cancel.clone();
        scan.finish(&old, Some(request.clone()), Duration::ZERO, Some(report()));
        assert!(!scan.finished && scan.report.is_none());
        drop(other);
        assert!(old.load(Ordering::Acquire));
        let token = scan.cancel.clone();
        scan.finish(
            &token,
            Some(request.clone()),
            Duration::ZERO,
            Some(report()),
        );
        assert_eq!(scan.report.as_ref(), Some(&report()));
        drop(scan);
        assert!(token.load(Ordering::Acquire));
    }

    #[test]
    fn localized_settings_separate_policy_from_verified_content() {
        let mut data = report();
        let row = &mut data.rows[0];
        let (title, english) = describe(row, false);
        let (chinese_title, chinese) = describe(row, true);
        assert_eq!(title, chinese_title);
        assert_eq!(title, "talos-language-python  0.3.0");
        for text in [
            "Managed",
            "wasm",
            "Verified",
            "Disabled",
            "Ineligible",
            "Session use unknown",
        ] {
            assert!(english.contains(text));
        }
        for text in [
            "托管",
            "wasm",
            "已验证",
            "已禁用",
            "本地不符合条件",
            "会话使用状态未知",
        ] {
            assert!(chinese.contains(text));
        }
        row.exclusion = Some(Exclusion::Removed);
        row.evidence = Evidence::Missing;
        row.version = None;
        assert!(describe(row, true).1.contains("未安装 · 已标记移除"));
        assert!(describe(row, false).1.contains("Missing · Marked removed"));
        data.issues.insert(Issue::Changed);
        assert!(issues(&data, true).contains("目录有变更"));
        assert!(issues(&data, false).contains("Store changed"));
    }
}
