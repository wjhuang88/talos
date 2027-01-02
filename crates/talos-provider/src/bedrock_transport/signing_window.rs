//! Bound the time between sampling the signing clock and HTTP admission.
use std::time::{Duration, SystemTime};
use tokio::time::Instant;

const MAX_AGE: Duration = Duration::from_secs(5);
const MAX_DRIFT: Duration = Duration::from_secs(1);

#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub(super) wall: SystemTime,
    monotonic: Instant,
}

#[derive(Debug, PartialEq)]
enum Rejection {
    Deadline,
    Clock,
    SignatureAge,
    #[cfg(test)]
    CredentialExpiry,
}

#[cfg(test)]
tokio::task_local! {
    static ADMISSION_ELAPSED: (Duration, Duration);
}

impl Sample {
    pub(super) fn now() -> Self {
        Self {
            wall: SystemTime::now(),
            monotonic: Instant::now(),
        }
    }

    pub(super) fn admit(self, deadline: Instant) -> talos_core::provider::ProviderResult<()> {
        let admitted = Self::now();
        #[cfg(test)]
        let admitted = ADMISSION_ELAPSED
            .try_with(|&(wall, elapsed)| Self {
                wall: self.wall + wall,
                monotonic: self.monotonic + elapsed,
            })
            .unwrap_or(admitted);
        check_window(self, admitted, deadline).map_err(|reason| {
            super::invalid(match reason {
                Rejection::Deadline => "Bedrock dispatch deadline exceeded",
                Rejection::Clock => "Bedrock signing clock discontinuity",
                Rejection::SignatureAge => "Bedrock signature too old",
                #[cfg(test)]
                Rejection::CredentialExpiry => "Bedrock credential expired",
            })
        })
    }
}

fn check_window(signed: Sample, admitted: Sample, deadline: Instant) -> Result<(), Rejection> {
    if admitted.monotonic >= deadline {
        return Err(Rejection::Deadline);
    }
    let wall = admitted
        .wall
        .duration_since(signed.wall)
        .map_err(|_| Rejection::Clock)?;
    let elapsed = admitted
        .monotonic
        .checked_duration_since(signed.monotonic)
        .ok_or(Rejection::Clock)?;
    if wall.abs_diff(elapsed) > MAX_DRIFT {
        return Err(Rejection::Clock);
    }
    if wall.max(elapsed) > MAX_AGE {
        return Err(Rejection::SignatureAge);
    }
    Ok(())
}

// Future managed-source policy only. Environment credentials have no lease.
#[cfg(test)]
const EXPIRY_MARGIN: Duration = Duration::from_secs(60);

#[cfg(test)]
fn check(
    signed: Sample,
    admitted: Sample,
    deadline: Instant,
    lease: Option<(Sample, SystemTime)>,
) -> Result<(), Rejection> {
    check_window(signed, admitted, deadline)?;
    if let Some((acquired, expiry)) = lease {
        if signed.wall < acquired.wall || signed.monotonic < acquired.monotonic {
            return Err(Rejection::Clock);
        }
        let since_acquisition = admitted.monotonic.duration_since(acquired.monotonic);
        let original_lifetime = expiry
            .duration_since(acquired.wall)
            .map_err(|_| Rejection::CredentialExpiry)?;
        let remaining = expiry
            .duration_since(admitted.wall)
            .map_err(|_| Rejection::CredentialExpiry)?;
        if remaining.min(original_lifetime.saturating_sub(since_acquisition)) <= EXPIRY_MARGIN {
            return Err(Rejection::CredentialExpiry);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    // Use a step representable by both Windows SystemTime and Instant.
    const TICK: Duration = Duration::from_millis(1);

    fn start() -> Sample {
        Sample {
            wall: SystemTime::UNIX_EPOCH + Duration::from_secs(100),
            monotonic: Instant::now(),
        }
    }

    fn advance(base: Sample, wall: Duration, elapsed: Duration) -> Sample {
        Sample {
            wall: base.wall + wall,
            monotonic: base.monotonic + elapsed,
        }
    }

    #[test]
    fn age_and_drift_are_inclusive_on_both_clocks() {
        let s = start();
        let deadline = s.monotonic + Duration::from_secs(30);
        for swap in [false, true] {
            let run = |a, b| {
                let (w, m) = if swap { (b, a) } else { (a, b) };
                check(s, advance(s, w, m), deadline, None)
            };
            assert_eq!(run(MAX_AGE, MAX_AGE - MAX_DRIFT), Ok(()));
            assert_eq!(run(MAX_AGE + TICK, MAX_AGE), Err(Rejection::SignatureAge));
            assert_eq!(
                run(MAX_AGE, MAX_AGE - MAX_DRIFT - TICK),
                Err(Rejection::Clock)
            );
        }
    }

    #[test]
    fn rollback_and_reaching_the_request_deadline_are_terminal() {
        let s = start();
        let deadline = s.monotonic + MAX_AGE;
        let later = advance(s, TICK, TICK);
        for sample in [
            Sample {
                wall: s.wall,
                ..later
            },
            Sample {
                monotonic: s.monotonic,
                ..later
            },
        ] {
            assert_eq!(check(later, sample, deadline, None), Err(Rejection::Clock));
        }
        assert_eq!(
            check(s, advance(s, MAX_AGE, MAX_AGE), deadline, None),
            Err(Rejection::Deadline)
        );
    }

    #[test]
    fn credential_margin_is_exclusive_and_uses_the_earlier_bound() {
        let s = start();
        let deadline = s.monotonic + Duration::from_secs(30);
        let cutoff = s.wall + EXPIRY_MARGIN + MAX_AGE;
        for sample in [
            advance(s, MAX_AGE, MAX_AGE - TICK),
            advance(s, MAX_AGE - TICK, MAX_AGE),
        ] {
            assert_eq!(check(s, sample, deadline, Some((s, cutoff + TICK))), Ok(()));
            for expiry in [cutoff, cutoff - TICK, s.wall - TICK] {
                assert_eq!(
                    check(s, sample, deadline, Some((s, expiry))),
                    Err(Rejection::CredentialExpiry)
                );
            }
        }
    }

    #[test]
    fn signing_again_cannot_extend_the_original_lease() {
        let acquired = start();
        let expiry = acquired.wall + EXPIRY_MARGIN + Duration::from_secs(30);
        let deadline = acquired.monotonic + Duration::from_secs(45);
        let signed = advance(acquired, Duration::from_secs(25), Duration::from_secs(29));
        let admitted = advance(signed, Duration::from_secs(1), Duration::from_secs(1));
        assert_eq!(
            check(signed, signed, deadline, Some((acquired, expiry))),
            Ok(())
        );
        assert_eq!(
            check(signed, admitted, deadline, Some((acquired, expiry))),
            Err(Rejection::CredentialExpiry)
        );
    }

    #[tokio::test]
    async fn post_signing_rejections_never_send_or_schedule_backoff() {
        use crate::bedrock_provider::{BedrockProvider, FIXTURE};
        use talos_core::{
            message::Message,
            provider::{LanguageModel, ProviderError, ProviderProgress},
            tool::ToolProtocol,
        };
        let mut server = mockito::Server::new_async().await;
        let never = server
            .mock("POST", mockito::Matcher::Any)
            .expect(0)
            .create_async()
            .await;
        let provider = FIXTURE
            .scope(server.url().parse().expect("fixture URL"), async {
                BedrockProvider::new(
                    "bedrock",
                    "example",
                    "us-east-1".into(),
                    None,
                    true,
                    talos_config::ProviderTimeoutConfig {
                        dispatch_timeout_secs: 30,
                        max_attempts: 3,
                        backoff_base_ms: 0,
                        backoff_max_ms: 0,
                        ..Default::default()
                    },
                )
                .expect("fixture provider")
            })
            .await;
        for (wall, elapsed, expected) in [
            (MAX_AGE + TICK, MAX_AGE + TICK, "Bedrock signature too old"),
            (
                MAX_DRIFT + TICK,
                Duration::ZERO,
                "Bedrock signing clock discontinuity",
            ),
            (
                Duration::from_secs(30),
                Duration::from_secs(30),
                "Bedrock dispatch deadline exceeded",
            ),
        ] {
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let error = ADMISSION_ELAPSED
                .scope(
                    (wall, elapsed),
                    provider.stream_with_protocol(
                        &[Message::User {
                            content: "hello".into(),
                        }],
                        &[],
                        ToolProtocol::Native,
                        tx,
                    ),
                )
                .await
                .expect_err("reject after signing");
            assert!(
                matches!(error, ProviderError::InvalidResponse(message) if message == expected)
            );
            assert!(matches!(
                rx.try_recv(),
                Ok(ProviderProgress::InitialDispatch { attempt: 0, .. })
            ));
            assert!(rx.try_recv().is_err());
        }
        never.assert_async().await;
    }
}
