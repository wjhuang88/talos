//! Session state shared by the authorized native helper entry points.
use super::{Backend, ExecutionControl, Failure, Window};
use talos_computer_helper::{
    ElementRef, ObservationRef, WriteOutcome, semantic_binding::SemanticBinding,
};
use uuid::Uuid;

#[cfg(target_os = "macos")]
type Handle = accessibility::AXUIElement;
#[cfg(target_os = "windows")]
type Handle = uiautomation::UIElement;

pub(super) struct NativeSession {
    pub(super) window: Window,
    pub(super) handle: Handle,
    #[cfg(target_os = "macos")]
    pub(super) application: Handle,
    #[cfg(target_os = "windows")]
    pub(super) api: uiautomation::UIAutomation,
    #[cfg(target_os = "windows")]
    pub(super) pid: u32,
    pub(super) snapshot: Option<SemanticBinding<(Handle, Handle)>>,
}

#[cfg(target_os = "macos")]
fn console_session_live() -> bool {
    use std::os::unix::fs::MetadataExt;
    let uid = rustix::process::getuid().as_raw();
    uid != 0 && std::fs::metadata("/dev/console").is_ok_and(|device| device.uid() == uid)
}

fn session_live(control: &ExecutionControl<'_>) -> bool {
    #[cfg(target_os = "macos")]
    if !console_session_live() {
        return false;
    }
    !control.stopped()
}

impl Backend for NativeSession {
    fn windows(
        &mut self,
        session: Uuid,
        control: &ExecutionControl<'_>,
    ) -> Result<Vec<Window>, Failure> {
        if !session_live(control) || session != self.window.session {
            return Err(Failure::StaleTarget);
        }
        Ok(vec![self.window])
    }

    fn observe_semantic(
        &mut self,
        window: Window,
        control: &ExecutionControl<'_>,
    ) -> Result<(ObservationRef, Vec<Uuid>), Failure> {
        self.snapshot = None;
        if window != self.window || !session_live(control) {
            return Err(Failure::StaleTarget);
        }
        let live = || session_live(control);
        #[cfg(target_os = "macos")]
        let snapshot = talos_computer_helper::macos::observe(
            &self.application,
            &self.handle,
            window,
            control.deadline,
            live,
        );
        #[cfg(target_os = "windows")]
        let snapshot = talos_computer_helper::windows::observe(
            &self.api,
            self.pid,
            &self.handle,
            window,
            control.deadline,
            live,
        );
        let snapshot = snapshot.ok_or(Failure::StaleTarget)?;
        let receipt = snapshot.receipt();
        self.snapshot = Some(snapshot);
        Ok(receipt)
    }

    fn set_value(
        &mut self,
        target: ElementRef,
        text: &str,
        control: &ExecutionControl<'_>,
    ) -> Result<(), Failure> {
        let snapshot = self.snapshot.as_mut().ok_or(Failure::StaleTarget)?;
        let live = || session_live(control);
        #[cfg(target_os = "macos")]
        let outcome = talos_computer_helper::macos::replace_value(
            &self.application,
            snapshot,
            target,
            text,
            live,
        );
        #[cfg(target_os = "windows")]
        let outcome = talos_computer_helper::windows::replace_value(
            &self.api, self.pid, snapshot, target, text, live,
        );
        match outcome {
            WriteOutcome::Completed => Ok(()),
            WriteOutcome::Refused => Err(Failure::StaleTarget),
            WriteOutcome::Indeterminate => {
                self.snapshot = None;
                Err(Failure::Indeterminate)
            }
        }
    }

    fn focus(&mut self, _: Window, _: &ExecutionControl<'_>) -> Result<(), Failure> {
        Err(Failure::Unsupported)
    }
}

/// Private two-window qualification entry. The launcher owns the target application.
pub(super) fn replay(args: &[String]) -> Result<(), &'static str> {
    let [pid, nonce, session, rest @ ..] = args else {
        return Err("expected fixture identity");
    };
    let pid: u32 = pid.parse().map_err(|_| "invalid fixture PID")?;
    if pid == 0 || pid > i32::MAX as u32 {
        return Err("invalid fixture PID");
    }
    Uuid::parse_str(nonce).map_err(|_| "invalid fixture nonce")?;
    let title = format!("Talos-I360-{nonce}-target");
    let session = Uuid::parse_str(session).map_err(|_| "invalid session")?;
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| "randomness unavailable")?;
    let window = Window {
        session,
        window: uuid::Builder::from_random_bytes(bytes).into_uuid(),
    };
    #[cfg(target_os = "macos")]
    let mut backend = {
        use accessibility::{AXAttribute, AXUIElement};
        if !rest.is_empty() {
            return Err("unexpected fixture arguments");
        }
        if !talos_computer_helper::macos::trusted() {
            return Err("Accessibility permission denied");
        }
        if !console_session_live() {
            return Err("fixture console session unavailable");
        }
        // The driver can survive logout and keep stdin open indefinitely.
        std::thread::Builder::new()
            .name("console-session".into())
            .spawn(|| {
                loop {
                    if !console_session_live() {
                        // End this standalone process even with a blocked pipe or AX call.
                        std::process::exit(1);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
            })
            .map_err(|_| "fixture console monitor unavailable")?;
        let application = AXUIElement::application(pid as i32);
        let mut matches = talos_computer_helper::macos::windows(&application, console_session_live)
            .ok_or("fixture inventory unavailable")?
            .into_iter()
            .filter(|w| {
                w.attribute(&AXAttribute::title())
                    .is_ok_and(|name| name.to_string() == title)
            });
        let handle = matches.next().ok_or("fixture window missing")?;
        if matches.next().is_some() {
            return Err("ambiguous fixture");
        }
        NativeSession {
            window,
            handle,
            application,
            snapshot: None,
        }
    };
    #[cfg(target_os = "windows")]
    let mut backend = {
        let [hwnd] = rest else {
            return Err("expected fixture HWND");
        };
        let hwnd: isize = hwnd.parse().map_err(|_| "invalid HWND")?;
        let api = uiautomation::UIAutomation::new().map_err(|_| "UIA unavailable")?;
        let handle = api
            .element_from_handle(hwnd.into())
            .map_err(|_| "fixture window missing")?;
        if handle.get_process_id().ok() != Some(pid)
            || handle.get_name().ok().as_ref() != Some(&title)
        {
            return Err("wrong fixture window");
        }
        NativeSession {
            window,
            handle,
            api,
            pid,
            snapshot: None,
        }
    };
    super::serve_session(
        std::io::stdin().lock(),
        std::io::stdout().lock(),
        &mut backend,
    )
}
