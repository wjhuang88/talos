//! Offline managed-source controls. No environment or filesystem access.
use super::*;

#[test]
fn earlier_expiry_must_exceed_the_fixed_margin() {
    let start = ClockSample {
        monotonic: Duration::from_secs(30),
        wall: Duration::from_secs(200),
    };
    for ttl_first in [true, false] {
        for seconds in [59, 60, 61, 100] {
            let mut value = material();
            let short = Duration::from_secs(seconds);
            let long = Duration::from_secs(600);
            value.ttl = Some(if ttl_first { short } else { long });
            value.absolute_expiry = Some(start.wall + if ttl_first { long } else { short });
            let result = Expiry::calculate(start, &value, ExpiryPolicy::FixedMinute);
            if seconds <= 60 {
                assert!(matches!(result, Err(CredentialError::Expiry)));
            } else {
                let expiry = result.expect("one fixed margin");
                let usable = Duration::from_secs(seconds - 60);
                assert_eq!(expiry.wall, start.wall + usable);
                assert_eq!(expiry.monotonic, start.monotonic + usable);
            }
            assert!(Expiry::calculate(start, &value, ExpiryPolicy::Proportional).is_ok());
        }
    }
}

#[tokio::test]
async fn slow_acquisition_cannot_restart_the_original_minute_margin() {
    for (mono, wall) in [(140, 1001), (101, 1040)] {
        let (resolver, _, mut started, clock, binding) =
            fixture_with_policy(ExpiryPolicy::FixedMinute);
        let (_sender, waiter, producer) = start(&resolver, binding, &mut started).await;
        // 100 seconds from acquisition start, minus 60 seconds once.
        clock.set(mono, wall);
        producer.release.send(()).expect("finish");
        assert_eq!(waiter.await.expect("join"), Err(CredentialError::Expiry));
        resolver.shutdown(deadline()).await.expect("shutdown");
    }
}

#[tokio::test]
async fn fixed_margin_is_scoped_to_its_own_resolver() {
    let (fixed, _, mut first, one, a) = fixture_with_policy(ExpiryPolicy::FixedMinute);
    let (default, _, mut second, two, b) = fixture();
    let x = install(&fixed, a, &mut first).await;
    let y = install(&default, b, &mut second).await;
    one.set(139, 1039);
    assert!(fixed.validate_current(a, x, deadline()).is_ok());
    one.set(140, 1040);
    two.set(140, 1040);
    assert_eq!(
        fixed.validate_current(a, x, deadline()),
        Err(CredentialError::Stale)
    );
    assert!(default.validate_current(b, y, deadline()).is_ok());
    two.set(190, 1090);
    assert_eq!(
        default.validate_current(b, y, deadline()),
        Err(CredentialError::Stale)
    );
    fixed.shutdown(deadline()).await.expect("shutdown");
    default.shutdown(deadline()).await.expect("shutdown");
}

#[tokio::test]
async fn returning_to_the_original_profile_cannot_republish_an_old_snapshot() {
    let (resolver, counters, mut started, _, original) =
        fixture_with_policy(ExpiryPolicy::FixedMinute);
    let a = original.spec();
    let b = BindingSpec {
        source: Uuid::new_v4(),
        ..a
    };
    let (_sender, waiter, old) = start(&resolver, original, &mut started).await;
    resolver
        .replace_profile(a.profile, &[b])
        .expect("rotate to B");
    assert_eq!(waiter.await.expect("join"), Err(CredentialError::Revoked));
    assert!(old.cancellation.is_cancelled());
    let second = bind(&resolver, b);
    let second_lease = install(&resolver, second, &mut started).await;
    resolver
        .replace_profile(a.profile, &[a])
        .expect("restore A");
    let restored = bind(&resolver, a);
    assert!(original != restored);
    let current = install(&resolver, restored, &mut started).await;
    old.release.send(()).expect("finish old producer last");
    wait_count(&resolver, 0).await;
    for stale in [original, second] {
        assert_eq!(
            resolver.validate_current(stale, current, deadline()),
            Err(CredentialError::Revoked)
        );
    }
    assert!(
        resolver
            .validate_current(restored, second_lease, deadline())
            .is_err()
    );
    assert!(
        resolver
            .validate_current(restored, current, deadline())
            .is_ok()
    );
    assert_eq!(counters.calls.load(Ordering::SeqCst), 3);
    resolver.shutdown(deadline()).await.expect("shutdown");
}

#[tokio::test]
async fn only_the_host_enrolled_tuple_can_acquire() {
    let (resolver, counters, mut started, _, binding) =
        fixture_with_policy(ExpiryPolicy::FixedMinute);
    let enrolled = binding.spec();
    let current = install(&resolver, binding, &mut started).await;
    for candidate in [
        BindingSpec {
            profile: Uuid::new_v4(),
            ..enrolled
        },
        BindingSpec {
            source: Uuid::new_v4(),
            ..enrolled
        },
        BindingSpec {
            account: Uuid::new_v4(),
            ..enrolled
        },
        BindingSpec {
            audience: Uuid::new_v4(),
            ..enrolled
        },
    ] {
        assert!(matches!(
            resolver.bind(
                candidate,
                SourceSelection::Explicit(&[Source::Dynamic(candidate.source)])
            ),
            Err(CredentialError::Configuration)
        ));
    }
    for selection in [
        SourceSelection::Omitted,
        SourceSelection::Explicit(&[Source::Static]),
        SourceSelection::Explicit(&[Source::Dynamic(enrolled.source), Source::Static]),
    ] {
        assert!(matches!(
            resolver.bind(enrolled, selection),
            Err(CredentialError::Configuration)
        ));
    }
    assert_eq!(counters.calls.load(Ordering::SeqCst), 1);
    assert!(
        resolver
            .validate_current(binding, current, deadline())
            .is_ok()
    );
    resolver.shutdown(deadline()).await.expect("shutdown");
}
