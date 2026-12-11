//! Retained native control identities for the current semantic snapshot.
use crate::{ElementRef, ObservationRef};
use std::{collections::HashMap, time::Instant};
use uuid::Uuid;

/// The active observation of a window and its single-use native control handles.
pub struct SemanticBinding<T> {
    observation: ObservationRef,
    expires: Instant,
    controls: HashMap<Uuid, T>,
}

impl<T> SemanticBinding<T> {
    /// Issue opaque references without exposing the native controls in the receipt.
    #[cfg(any(feature = "macos-ax", feature = "windows-uia"))]
    pub fn issue(window: crate::WindowRef, expires: Instant, controls: Vec<T>) -> Option<Self> {
        fn fresh() -> Option<Uuid> {
            let mut bytes = [0; 16];
            getrandom::fill(&mut bytes).ok()?;
            Some(uuid::Builder::from_random_bytes(bytes).into_uuid())
        }
        if controls.len() > 256 {
            return None;
        }
        let observation = ObservationRef {
            window,
            observation: fresh()?,
        };
        let controls = controls
            .into_iter()
            .map(|control| Some((fresh()?, control)))
            .collect::<Option<Vec<_>>>()?;
        Self::new(observation, expires, controls)
    }

    /// Return only the snapshot and element identities for the semantic receipt.
    pub fn receipt(&self) -> (ObservationRef, Vec<Uuid>) {
        (self.observation, self.controls.keys().copied().collect())
    }

    /// Bind controls to an already-issued snapshot; reject ambiguous element identities.
    pub fn new(
        observation: ObservationRef,
        expires: Instant,
        controls: Vec<(Uuid, T)>,
    ) -> Option<Self> {
        if controls.len() > 256 || expires <= Instant::now() {
            return None;
        }
        let count = controls.len();
        let controls: HashMap<_, _> = controls.into_iter().collect();
        (controls.len() == count).then_some(Self {
            observation,
            expires,
            controls,
        })
    }

    /// Check that the observation remains current at the native dispatch boundary.
    pub fn is_live(&self) -> bool {
        Instant::now() < self.expires
    }

    /// Consume the native handle before attempting the write. A failed write cannot be replayed.
    pub fn take(&mut self, target: ElementRef) -> Option<T> {
        if Instant::now() >= self.expires {
            self.controls.clear();
            return None;
        }
        if target.observation != self.observation {
            return None;
        }
        self.controls.remove(&target.element)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WindowRef;
    use std::time::Duration;
    #[test]
    fn native_control_is_session_snapshot_bound_and_consumed_once() {
        let observation = ObservationRef {
            window: WindowRef {
                session: Uuid::from_u128(1),
                window: Uuid::from_u128(2),
            },
            observation: Uuid::from_u128(3),
        };
        let target = ElementRef {
            observation,
            element: Uuid::from_u128(4),
        };
        let expires = Instant::now() + Duration::from_secs(60);
        let mut binding = SemanticBinding::new(observation, expires, vec![(target.element, 42)])
            .expect("snapshot");
        let mut wrong_session = target;
        wrong_session.observation.window.session = Uuid::from_u128(5);
        assert_eq!(binding.take(wrong_session), None);
        let mut stale = target;
        stale.observation.observation = Uuid::from_u128(6);
        assert_eq!(binding.take(stale), None);
        assert_eq!(binding.take(target), Some(42));
        assert_eq!(binding.take(target), None);
        assert!(
            SemanticBinding::new(
                observation,
                expires,
                vec![(target.element, 1), (target.element, 2)]
            )
            .is_none()
        );
    }
}
