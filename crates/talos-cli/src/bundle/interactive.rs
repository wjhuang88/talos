//! Private TUI choices. No command, preview, answer or path enters conversation IO.

#[cfg(test)]
mod tests;

use super::{direct, requests, store_path, transport::Client};
use crate::session_transition::{SessionPlugins, session_plugins};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard},
};
use talos_core::session::SessionOp;
use talos_plugin::{
    ResolutionLimits,
    signed::{
        Error, demand,
        discovery::{self, Evidence, Exclusion},
        download::{DirectLanguage as Language, Language as SignedLanguage},
    },
};
use talos_text::{HighlightProvider, LanguageId};
use talos_tui::language::{Choice, Page, Request};
use tokio::sync::{mpsc, oneshot, watch};
use tokio_util::sync::CancellationToken;

type Sender = mpsc::Sender<SessionOp>;
type Response = Result<Option<Vec<u8>>>;
type Result<T> = std::result::Result<T, Error>;

enum Offer {
    Direct,
    Managed(Box<demand::Offer>),
}

struct Session {
    default_store: bool,
    route: watch::Sender<Sender>,
    origin: Sender,
    plugins: SessionPlugins,
    root: PathBuf,
    cancel: CancellationToken,
}

impl Session {
    fn current(&self) -> bool {
        self.permit().is_ok()
    }

    // The watch read guard serializes sender publication. The retirement
    // guard also covers the earlier withdrawal and this panel's cancellation.
    fn permit(&self) -> Result<(watch::Ref<'_, Sender>, MutexGuard<'_, bool>)> {
        let route = self.route.borrow();
        let retired = self.plugins.retired.lock().map_err(|_| Error::Session)?;
        if *retired
            || self.route.is_closed()
            || !route.same_channel(&self.origin)
            || self.cancel.is_cancelled()
            || self.origin.is_closed()
        {
            return Err(Error::Cancelled);
        }
        let current = session_plugins(&self.origin).ok_or(Error::Session)?;
        if !Arc::ptr_eq(&current.retired, &self.plugins.retired)
            || !Arc::ptr_eq(&current.sources, &self.plugins.sources)
            || !match (&current.languages, &self.plugins.languages) {
                (None, None) => true,
                (Some(a), Some(b)) => Arc::ptr_eq(a, b) && a.is_published(),
                _ => false,
            }
        {
            return Err(Error::Session);
        }
        Ok((route, retired))
    }

    fn stop(&self) {
        let _guard = self.plugins.retired.lock();
        self.cancel.cancel();
    }

    fn local(&self, language: Language) -> Result<(String, bool, Option<Offer>)> {
        let name = language.name();
        let mut bound = false;
        let mut builtin = false;
        let route = if let Some(routes) = self.plugins.languages.as_ref()
            && let Some(package) = routes.bound_package(name)
        {
            bound = true;
            let managed = routes.managed.iter().find(|b| b.language().name() == name);
            let available = managed.is_none_or(|b| b.recheck(|| !self.current()).is_ok())
                && LanguageId::parse(name).is_some_and(|id| routes.context.supports(&id));
            let label = if discovery::is_display_label(package) {
                package
            } else {
                "[hidden]"
            };
            if available && let Some(binding) = managed {
                let choice = if binding.from_saved_choice() {
                    "saved choice"
                } else {
                    "explicit choice"
                };
                let state = if binding.is_initialized() {
                    "initialized"
                } else {
                    "waiting for first use"
                };
                format!(
                    "Session provider bound to {label} {} ({choice}, {state}).",
                    binding.version()
                )
            } else if available
                && let Some(binding) = routes.direct.iter().find(|b| b.language == language)
            {
                format!(
                    "Session provider bound to {label} {} (GitHub Release, publisher unverified). To remove for future sessions, run talos bundle remove {name}.",
                    binding.version
                )
            } else if available {
                format!("Session provider bound to {label}.")
            } else {
                format!(
                    "Session provider {label} stopped or uncertain. Check /plugins and start a new session."
                )
            }
        } else {
            builtin = talos_text::KNOWN_LANGUAGES
                .iter()
                .any(|info| info.id == name && info.builtin_support().grammar_available);
            if builtin {
                "Built-in support available. Keep using it by default.".to_owned()
            } else {
                "No local provider. Source stays plain text and symbol queries are unavailable."
                    .to_owned()
            }
        };
        let signed = SignedLanguage::from_name(name);
        let (report, managed_offer) = if let Some(signed) = signed {
            let inspection = demand::inspect(
                &self.root,
                signed,
                &self.plugins.sources,
                ResolutionLimits::default(),
                || !self.current(),
            )?;
            (inspection.report, inspection.offer)
        } else {
            // Direct-only targets have no signed catalog row. Still account
            // for local exclusions, conflicting components and incomplete scans.
            (
                discovery::inspect(&self.root, Some(&self.plugins.sources), || !self.current()),
                None,
            )
        };
        let id = language.id();
        let mut text = format!("{name}   /   {id}\n{route}\n");
        let collision = report
            .rows
            .iter()
            .any(|r| r.component_id.as_deref() == Some(id) && r.bundle_id.as_deref() != Some(id));
        let Some(row) = report
            .rows
            .iter()
            .find(|row| row.bundle_id.as_deref() == Some(id))
        else {
            if signed.is_none() && !bound && !collision && report.issues.is_empty() {
                return Ok(self.direct_offer(text, builtin));
            }
            if !bound {
                text.push_str("Unknown or conflicting package state. Check /plugins.");
            }
            return Ok((text, builtin, None));
        };
        // An unrecognized managed ID can also be a verified local package.
        // Only the signed selector can authorize a managed language session.
        if signed.is_none() {
            text.push_str(match row.exclusion {
                Some(Exclusion::Disabled) => "Disabled by local policy. Review talos bundle policy.",
                Some(Exclusion::Removed) => "Removal recorded. Review talos bundle policy.",
                None => "Managed entry found for this direct-only language. Check /plugins and talos bundle list.",
            });
            return Ok((text, builtin, None));
        }
        let status = match (row.exclusion, row.evidence) {
            (Some(Exclusion::Disabled), _) => {
                "Disabled by local policy. Review the exclusion with talos bundle policy."
            }
            (Some(Exclusion::Removed), _) | (_, Evidence::Removed) => {
                "Removal recorded. Check bundle status before a manual reinstall."
            }
            (_, Evidence::Expired) => "Expired. Review fresh signed evidence manually.",
            (_, Evidence::Withdrawn) => "Withdrawn. Review a different signed release.",
            _ if !report.issues.is_empty() => {
                "Incomplete or changing inventory. Check /plugins and bundle status. Recover interrupted installs with the manual bundle commands."
            }
            _ if collision || row.conflict == Some(true) => {
                "Conflicting component. Inspect /plugins before choosing a package."
            }
            (_, Evidence::Verified) if row.eligible == Some(true) => {
                let active = self.plugins.languages.as_ref().is_some_and(|routes| {
                    routes.managed.iter().any(|b| {
                        b.language().name() == name
                            && b.is_active()
                            && Some(b.version()) == row.version.as_deref()
                    })
                });
                if active {
                    "Installed and bound in this session."
                } else {
                    text.push_str(&format!("Installed, not selected here. Preview with talos bundle session {name} in the same store.\n"));
                    "Review the root and use --use-language separately for a new session."
                }
            }
            (_, Evidence::Missing) => "No managed installation.",
            _ => "Package unavailable or uncertain. Inspect /plugins and bundle status.",
        };
        text.push_str(status);
        let offer = managed_offer
            .filter(|_| !bound)
            .map(|o| Offer::Managed(Box::new(o)));
        if !bound
            && report.issues.is_empty()
            && row.evidence == Evidence::Missing
            && row.exclusion.is_none()
            && !collision
            && offer.is_none()
        {
            text.push_str(
                "\nNo approved official package in the signed catalog. No network request.",
            );
            return Ok(self.direct_offer(text, builtin));
        }
        Ok((text, builtin, offer))
    }

    fn direct_offer(&self, mut text: String, builtin: bool) -> (String, bool, Option<Offer>) {
        if !self.default_store {
            return (text, builtin, None);
        }
        text.push_str(
            "\nA direct GitHub Release is available separately, without publisher verification.",
        );
        (text, builtin, Some(Offer::Direct))
    }
}

struct Dialog {
    session: Arc<Session>,
    pages: mpsc::UnboundedSender<Page>,
    language: Language,
    suppressed: Arc<Mutex<Vec<Language>>>,
}

impl Dialog {
    fn ask(&self, text: String, choices: Vec<Choice>) -> Result<Choice> {
        let (reply, answer) = oneshot::channel();
        self.session.permit().map(drop)?;
        self.pages
            .send(Page {
                text,
                choices,
                reply: Some(reply),
            })
            .map_err(|_| Error::Cancelled)?;
        let answer = answer.blocking_recv().map_err(|_| Error::Cancelled)?;
        self.session.permit().map(drop)?;
        Ok(answer)
    }

    fn run(&self, retry: bool) -> Result<String> {
        let session = &self.session;
        let cancelled = || !session.current();
        let name = self.language.name();
        let (text, builtin, offer) = session.local(self.language)?;
        let Some(offer) = offer else {
            return Ok(text);
        };
        {
            let mut seen = self.suppressed.lock().map_err(|_| Error::Session)?;
            if !seen.contains(&self.language) {
                seen.push(self.language);
            } else if !retry {
                return Ok(format!(
                    "{text}\nSkipped for this session. Use /language {name} retry to ask again."
                ));
            }
        }
        if builtin && self.ask(text.clone(), vec![Choice::External])? != Choice::External {
            return Err(Error::Consent);
        }
        let Offer::Managed(mut offer) = offer else {
            // A separate decision, never a retry after a failed signed request.
            let info = format!(
                "{text}\nDownload {} {} from {}?\n{}\nThis replaces the direct {name} download and selects it for future sessions. The current session stays unchanged. Undo with talos bundle remove {name}.",
                self.language.id(),
                self.language.version(),
                self.language.github_base(self.language.version())?,
                direct::NOTICE
            );
            if self.ask(info, vec![Choice::Install])? != Choice::Install {
                return Err(Error::Consent);
            }
            let dir = session.root.with_file_name("release-languages");
            return Ok(
                match direct::add(
                    &dir,
                    self.language,
                    Client::default(),
                    &session.cancel,
                    || Ok(session.permit()?),
                ) {
                    Ok(()) => format!(
                        "Added {name} {}. Start a new session to use it.",
                        self.language.version()
                    ),
                    Err(_) => format!(
                        "Direct {name} download stopped. No selection changed. Check talos bundle list and retry with talos bundle add {name}."
                    ),
                },
            );
        };
        loop {
            let (site, mirror) = offer.sites();
            let mut actions = vec![Choice::Review, Choice::Disable];
            if mirror.is_some() {
                actions.push(Choice::Swap);
            }
            let info = format!(
                "{text}\nOfficial publisher {}\nPackage {} {}\nFirst {site}\nAlternate {}\nReview contacts these sites for signed metadata only.\nEsc skips. Use /language {name} retry to ask again.",
                offer.publisher(),
                self.language.id(),
                offer.version(),
                mirror.unwrap_or("none")
            );
            match self.ask(info, actions)? {
                Choice::Swap if mirror.is_some() => offer.swap_sites(),
                Choice::Review => break,
                Choice::Disable => {
                    let preview = offer.preview_disable(ResolutionLimits::default(), cancelled)?;
                    if self.ask(
                        format!("Disable {name} in this store?\n{}", preview.details()),
                        vec![Choice::ConfirmDisable],
                    )? != Choice::ConfirmDisable
                    {
                        return Err(Error::Consent);
                    }
                    preview.confirm(ResolutionLimits::default(), cancelled, || session.permit())?;
                    return Ok(format!(
                        "Disabled {}. No files removed.",
                        self.language.id()
                    ));
                }
                _ => return Err(Error::Consent),
            }
        }
        let limits = ResolutionLimits::default();
        let version = offer.version().to_owned();
        let mut client = Client::default();
        let fetch =
            session.transport(&mut client, offer.sites(), self.language, &version, limits)?;
        let review = offer.review(limits, cancelled, fetch)?;
        if self.ask(review.details().to_owned(), vec![Choice::Install])? != Choice::Install {
            return Err(Error::Consent);
        }
        let mut client = Client::default();
        let fetch =
            session.transport(&mut client, review.sites(), self.language, &version, limits)?;
        let source = review.install(limits, cancelled, fetch, || session.permit())?;
        Ok(format!(
            "Installed {} inactive from {source}\nPreview use separately with talos bundle session {name} in the same store.",
            self.language.id()
        ))
    }
}

impl Session {
    fn transport<'a>(
        &'a self,
        client: &'a mut Client,
        sites: (&'static str, Option<&'static str>),
        language: Language,
        version: &str,
        limits: ResolutionLimits,
    ) -> Result<impl FnMut(&str, &str, usize) -> Response + 'a> {
        let deadline = tokio::time::Instant::now() + limits.timeout;
        // A reviewed GitHub site can renew the index while retaining the package.
        // configure reconstructs the full URL for this language before any request.
        let release = match sites.0.strip_prefix("https://github.com/") {
            Some(path) => path
                .strip_suffix('/')
                .and_then(|base| base.rsplit_once("-v"))
                .map(|(_, tag)| tag)
                .ok_or(Error::Endpoint)?,
            None => version,
        };
        client.configure(sites, language, release)?;
        Ok(requests(
            client,
            sites.0,
            sites.1.is_some(),
            &self.cancel,
            deadline,
        ))
    }
}

fn report(pages: &mpsc::UnboundedSender<Page>, text: String) {
    let _ = pages.send(Page {
        text,
        choices: Vec::new(),
        reply: None,
    });
}

fn unavailable(text: &str) -> Request {
    let (tx, pages) = mpsc::unbounded_channel();
    report(&tx, text.to_owned());
    Request {
        pages,
        current: Box::new(|| true),
        cancel: Box::new(|| {}),
    }
}

// A saved choice for the other language also supplies Some(default_root).
// Only a different profile prevents offering a direct install here.
fn session_store(store: Option<PathBuf>, default: Option<PathBuf>) -> Option<(PathBuf, bool)> {
    match store {
        Some(path) => {
            let is_default = default.as_ref() == Some(&path);
            Some((path, is_default))
        }
        None => default.map(|path| (path, true)),
    }
}

pub(crate) fn handler(route: watch::Sender<Sender>) -> impl FnMut(&str, bool) -> Request + Send {
    let mut previous: Option<std::sync::Weak<Mutex<bool>>> = None;
    let mut suppressed = Arc::new(Mutex::new(Vec::new()));
    move |name, retry| {
        let Some(language) = Language::from_name(name) else {
            return unavailable(
                "Use /language rust or another language listed with a download ID in talos diagnostics languages. Add retry to revisit a skipped choice.",
            );
        };
        let origin = route.borrow().clone();
        let Some(plugins) = session_plugins(&origin) else {
            return unavailable(
                "Session information unavailable. Resume the session and retry locally.",
            );
        };
        let store = plugins.languages.as_ref().and_then(|l| l.store.clone());
        let Some((root, default_store)) = session_store(store, store_path(&None).ok()) else {
            return unavailable("No private store available. Check the user directory.");
        };
        if !previous
            .as_ref()
            .and_then(|s| s.upgrade())
            .is_some_and(|retired| Arc::ptr_eq(&retired, &plugins.retired))
        {
            previous = Some(Arc::downgrade(&plugins.retired));
            suppressed = Arc::new(Mutex::new(Vec::new()));
        }
        let session = Arc::new(Session {
            default_store,
            route: route.clone(),
            origin,
            plugins,
            root,
            cancel: CancellationToken::new(),
        });
        if !session.current() {
            return unavailable("Session changing. Retry locally.");
        }
        let (tx, pages) = mpsc::unbounded_channel();
        let dialog = Dialog {
            session: session.clone(),
            pages: tx.clone(),
            language,
            suppressed: suppressed.clone(),
        };
        let worker = session.clone();
        tokio::spawn(async move {
            let result = tokio::task::spawn_blocking(move || dialog.run(retry)).await;
            if worker.current() {
                let text = match result {
                    Ok(Ok(text)) => text,
                    _ => format!(
                        "Language request stopped. Check /plugins and talos bundle list. Use /language {} retry to inspect again.",
                        language.name()
                    ),
                };
                report(&tx, text);
            }
        });
        let current = session.clone();
        Request {
            pages,
            current: Box::new(move || current.current()),
            cancel: Box::new(move || session.stop()),
        }
    }
}
