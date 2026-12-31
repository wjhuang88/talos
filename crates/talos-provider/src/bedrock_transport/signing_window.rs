//! Offline model for the I447 decision gate. No production dispatch uses it yet.
use std::time::{Duration, Instant, SystemTime};

const MAX_AGE: Duration = Duration::from_secs(5);
const MAX_DRIFT: Duration = Duration::from_secs(1);
const EXPIRY_MARGIN: Duration = Duration::from_secs(60);

#[derive(Clone, Copy)]
struct Sample {
    wall: SystemTime,
    monotonic: Instant,
}

#[derive(Debug, PartialEq)]
enum Rejection {
    Deadline,
    Clock,
    SignatureAge,
    CredentialExpiry,
}

fn check(
    signed: Sample,
    admitted: Sample,
    deadline: Instant,
    // Raw source expiration, never an already adjusted resolver deadline.
    lease: Option<(Sample, SystemTime)>,
) -> Result<(), Rejection> {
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
}
