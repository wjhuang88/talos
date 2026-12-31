//! Private grants and follow-up checks for the opt-in action profile.
use super::super::is_effect;
use super::*;
use talos_core::computer::{InputTarget, ObservationRef, WindowRef};

struct Disclosure {
    policy: Arc<Policy>,
    id: ObservationRef,
}

#[async_trait::async_trait]
impl talos_core::provider::ImageDisclosure for Disclosure {
    fn live(&self) -> bool {
        self.policy.image_input.load(Ordering::Acquire)
            && self.policy.live()
            && self
                .policy
                .actions
                .as_ref()
                .is_some_and(|a| a.current_image(&self.id))
    }

    async fn withdrawn(&self) {
        tokio::select! {
            () = self.policy.stop.cancelled() => {},
            () = self.policy.session.events.closed() => {},
            () = tokio::time::sleep_until(self.policy.expires) => {},
        }
    }
}

impl Policy {
    pub(super) async fn action_grant(
        &self,
        request: &ComputerRequest,
        actions: &Actions,
    ) -> Option<ComputerGrant> {
        let op = request.clone().into_operation();
        let visual = matches!(
            op,
            Op::Observe(_)
                | Op::Click { .. }
                | Op::Scroll { .. }
                | Op::TypeText { .. }
                | Op::PressKey { .. }
        );
        let allowed =
            || (!visual || self.image_input.load(Ordering::Acquire)) && actions.permits(&op);
        if !allowed() {
            return None;
        }
        let mut deadline = self.expires;
        let action = match &op {
            Op::Capabilities {} => "Checking supported operations",
            Op::OpenSession {} => "Opening access",
            Op::ListWindows { .. } => "Checking the active window",
            Op::CloseSession { .. } => "Closing access",
            Op::ObserveSemantic(window) => {
                if !actions.target.requires_visual()
                    && self.visual.swap(false, Ordering::AcqRel)
                    && self.image_input.load(Ordering::Acquire)
                    && actions.can_capture()
                {
                    self.review_vision(actions, window).await?;
                }
                "Inspecting control labels"
            }
            Op::Observe(_) => "Observing the approved window",
            op if is_effect(op) => {
                let (effect, expires) = actions.review(op)?;
                deadline = deadline.min(expires);
                tokio::time::timeout_at(
                    deadline,
                    self.session.ask(|approve| ComputerEvent::Action {
                        target: self.app.as_ref().into(),
                        effect,
                        request: request.clone(),
                        approve,
                    }),
                )
                .await
                .ok()?
                .ok()?;
                "Performing the reviewed action"
            }
            _ => return None,
        };
        if !self.live() || Instant::now() >= deadline || !allowed() {
            return None;
        }
        self.session
            .events
            .try_send(ComputerEvent::Activity {
                target: self.app.as_ref().into(),
                action,
                stop: self.task.clone(),
            })
            .ok()?;
        Some(ComputerGrant::new(
            request.clone(),
            deadline.min(Instant::now() + Duration::from_secs(20)),
            self.stop.child_token(),
        ))
    }

    // Closing an optional question declines that scope only. A transport
    // failure, elapsed review or lost task still terminates the operation.
    async fn review_vision(&self, actions: &Actions, window: &WindowRef) -> Option<()> {
        for disclose in [false, true] {
            if !self.live() {
                return None;
            }
            let target = self.app.as_ref().into();
            let (approve, answer) = oneshot::channel();
            let window = window.clone();
            let question = if disclose {
                ComputerEvent::Disclose {
                    target,
                    window,
                    approve,
                }
            } else {
                ComputerEvent::Capture {
                    target,
                    window,
                    approve,
                }
            };
            let deadline = (Instant::now() + REVIEW).min(self.expires);
            self.session.events.try_send(question).ok()?;
            let result = tokio::select! {
                biased;
                () = self.stop.cancelled() => return None,
                () = self.session.events.closed() => return None,
                result = tokio::time::timeout_at(deadline, answer) => result.ok()?,
            };
            if !self.live() || Instant::now() >= deadline {
                return None;
            }
            if result.is_err() {
                return (!actions.target.requires_visual()).then_some(());
            }
        }
        if self.image_input.load(Ordering::Acquire) {
            actions.allow_vision();
        }
        Some(())
    }
}

// Every change consumes the old snapshot. Verification is a new read with
// its own live grant and cannot issue another effect.
pub(super) fn verification(op: &Op) -> Option<Op> {
    let window = match op {
        Op::InvokeElement(target) | Op::SetValue { target, .. } => {
            return Some(Op::ObserveSemantic(target.observation.window.clone()));
        }
        Op::Click {
            target: InputTarget::Pixel { observation, .. },
        }
        | Op::Scroll {
            target: InputTarget::Pixel { observation, .. },
            ..
        }
        | Op::TypeText { observation, .. }
        | Op::PressKey { observation, .. } => &observation.window,
        _ => return None,
    };
    Some(Op::Observe(window.clone()))
}

impl Binding {
    async fn follow_up(&self, op: Op) -> Result<PreparedExecutionOutput, Error> {
        if !self.policy.live() {
            return Err(Error::Denied);
        }
        let invocation = DesktopInvocation {
            host: self.host.upgrade().ok_or(Error::Denied)?,
            request: ComputerRequest::new(op).map_err(|_| Error::Denied)?,
            deadline: self.policy.expires.min(Instant::now() + REVIEW),
            session: self.policy.stop.child_token(),
        };
        let inner = Box::new(invocation).authorize().await?;
        Ok(inner.execute_with_attachments().await)
    }

    pub(super) async fn finish(
        &mut self,
        op: &Op,
        mut output: PreparedExecutionOutput,
    ) -> Result<PreparedExecutionOutput, Error> {
        if let Some(actions) = self.policy.actions.as_deref() {
            if matches!(op, Op::Capabilities {}) {
                output = self.follow_up(Op::OpenSession {}).await?;
            } else if let Some(check) = verification(op) {
                output = self.follow_up(check).await?;
            }
            if output.output.result.is_error {
                return Err(Error::Denied);
            }
            let receipt: ComputerSuccess =
                serde_json::from_str(&output.output.result.content).map_err(|_| Error::Denied)?;
            if let ComputerSuccess::Windows(windows) = &receipt
                && actions.target.requires_visual()
                && self.policy.visual.load(Ordering::Acquire)
            {
                let window = windows.first().ok_or(Error::Denied)?;
                self.policy
                    .review_vision(actions, window)
                    .await
                    .ok_or(Error::Denied)?;
                if !self.policy.image_input.load(Ordering::Acquire) {
                    return Err(Error::Denied);
                }
            }
            if let ComputerSuccess::Observed { observation, .. } = &receipt {
                if output.images.len() != 1 || !self.policy.image_input.load(Ordering::Acquire) {
                    return Err(Error::Denied);
                }
                let image = output.images.pop().ok_or(Error::Denied)?;
                output.images.push(image.restrict(Arc::new(Disclosure {
                    policy: self.policy.clone(),
                    id: observation.clone(),
                })));
            }
            if !self.policy.live() {
                return Err(Error::Denied);
            }
            output.output.result.content = actions.project(&receipt).map_err(|_| Error::Denied)?;
        } else {
            self.inventory.record(
                serde_json::from_str(&output.output.result.content).map_err(|_| Error::Denied)?,
            );
        }
        Ok(output)
    }
}
