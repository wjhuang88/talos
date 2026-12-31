//! Per-turn tool execution ledger.
//!
//! A provider may resend a tool call after a transport/protocol failure.  Once
//! admission has completed, the runtime must assume that execution can have
//! reached the tool even when no result was observed.  The ledger therefore
//! reserves a logical call before invocation and never releases a reservation
//! on cancellation or error.  This is deliberately in-memory and agent-local;
//! durable replay custody belongs to the session layer.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::repetition::Key as Operation;
use talos_core::message::{MessageToolResult, ToolCall};
use talos_plugin::TurnId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Started,
    Completed,
    Unconfirmed,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Key {
    turn: TurnId,
    call_id: String,
}

struct Record {
    operation: Operation,
    protected: bool,
    state: State,
}

/// The result of attempting to reserve a logical tool call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReservationError {
    /// The same call identity was already admitted or executed.
    AlreadyReserved,
    /// A provider reused an id for a different call payload.
    IdentityConflict,
}

/// Agent-local ledger that prevents one logical call from being executed twice.
#[derive(Clone, Default)]
pub(crate) struct ExecutionLedger {
    records: Arc<Mutex<HashMap<Key, Record>>>,
}

impl ReservationError {
    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::AlreadyReserved => {
                "tool call was already admitted or may have started; refusing replay"
            }
            Self::IdentityConflict => {
                "tool call id was reused with different arguments; refusing execution"
            }
        }
    }
}

impl Record {
    fn replay_error(&self, operation: &Operation) -> ReservationError {
        if &self.operation == operation {
            ReservationError::AlreadyReserved
        } else {
            ReservationError::IdentityConflict
        }
    }
}

impl ExecutionLedger {
    /// Reject known replays before requesting another approval. Absence never
    /// authorizes execution. The final atomic reservation remains mandatory.
    pub(crate) fn replay_error(&self, turn: TurnId, call: &ToolCall) -> Option<ReservationError> {
        let key = Key {
            turn,
            call_id: call.id.clone(),
        };
        self.records
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(&key)
            .map(|record| record.replay_error(&Operation::new(call, None)))
    }

    pub(crate) fn reserve(&self, turn: TurnId, call: &ToolCall) -> Result<(), ReservationError> {
        let key = Key {
            turn,
            call_id: call.id.clone(),
        };
        let operation = Operation::new(call, None);
        self.reserve_operation(key, operation)
    }

    pub(crate) fn reserve_original(
        &self,
        turn: TurnId,
        call: &ToolCall,
        operation: Operation,
    ) -> Result<(), ReservationError> {
        self.reserve_operation(
            Key {
                turn,
                call_id: call.id.clone(),
            },
            operation,
        )
    }

    fn reserve_operation(&self, key: Key, operation: Operation) -> Result<(), ReservationError> {
        let mut records = self
            .records
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(previous) = records.get(&key) {
            return Err(previous.replay_error(&operation));
        }
        use crate::tool_recovery::{Stage, stage};
        let stage = stage();
        if stage != Stage::Ordinary
            && records.iter().any(|(prior, record)| {
                prior.turn == key.turn
                    && (stage == Stage::Bound || record.protected)
                    && record.operation == operation
            })
        {
            return Err(ReservationError::AlreadyReserved);
        }
        records.insert(
            key,
            Record {
                operation,
                protected: false,
                state: State::Started,
            },
        );
        Ok(())
    }

    /// Compare with actual admitted operations (including hook edits), never
    /// with a public placeholder. After correction protect just that prefix.
    pub(crate) fn overlaps(
        &self,
        turn: TurnId,
        id: &str,
        operation: Option<&Operation>,
        prefix_only: bool,
    ) -> bool {
        self.records
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .any(|(key, record)| {
                key.turn == turn
                    && (!prefix_only || record.protected)
                    && (key.call_id == id || Some(&record.operation) == operation)
            })
    }

    pub(crate) fn protect_prefix(&self, turn: TurnId) {
        for (key, record) in self
            .records
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter_mut()
        {
            if key.turn == turn {
                record.protected = true;
            }
        }
    }

    /// A failed result after admission is not proof that an effect did not
    /// occur. Consult this only for automatic argument correction.
    pub(crate) fn unconfirmed(&self, turn: TurnId) -> bool {
        self.records
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .iter()
            .any(|(key, record)| key.turn == turn && record.state != State::Completed)
    }

    pub(crate) fn complete(&self, turn: TurnId, call: &ToolCall, confirmed: bool) {
        let key = Key {
            turn,
            call_id: call.id.clone(),
        };
        let mut records = self
            .records
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(record) = records.get_mut(&key) {
            record.state = if confirmed {
                State::Completed
            } else {
                State::Unconfirmed
            };
        }
    }

    /// A result hook can reject a receipt after the tool returned. Keep
    /// the actual disposition without revealing either version of the output.
    /// A pre-admission refusal must never manufacture a successful result.
    pub(crate) fn withheld_receipt(
        &self,
        turn: TurnId,
        call: &ToolCall,
    ) -> Option<MessageToolResult> {
        let confirmed = self.state(turn, call)? == State::Completed;
        Some(MessageToolResult {
            tool_use_id: call.id.clone(),
            is_error: !confirmed,
            content: if confirmed {
                "Tool reported success. Output withheld. Do not repeat this operation."
            } else {
                "Tool outcome unknown. Output withheld. Verify before continuing."
            }
            .into(),
        })
    }

    fn state(&self, turn: TurnId, call: &ToolCall) -> Option<State> {
        let key = Key {
            turn,
            call_id: call.id.clone(),
        };
        self.records
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(&key)
            .map(|record| record.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call(id: &str, input: serde_json::Value) -> ToolCall {
        ToolCall {
            id: id.into(),
            name: "write_file".into(),
            input,
        }
    }

    #[tokio::test]
    async fn bound_reservation_rechecks_the_actual_operation() {
        use crate::tool_recovery::{STAGE, Stage};
        let ledger = ExecutionLedger::default();
        let turn = TurnId::new();
        let once = call("first", json!({"path":"a"}));
        let replay = call("second", once.input.clone());
        ledger.reserve(turn, &once).expect("admitted");
        ledger.complete(turn, &once, true);
        STAGE
            .scope(std::cell::Cell::new(Stage::Bound), async {
                assert_eq!(
                    ledger.reserve(turn, &replay),
                    Err(ReservationError::AlreadyReserved)
                );
                assert!(ledger.withheld_receipt(turn, &replay).is_none());
                assert!(ledger.reserve(TurnId::new(), &replay).is_ok());
            })
            .await;
        // The ordinary repetition policy is unchanged outside correction.
        ledger.reserve(turn, &replay).expect("ordinary new id");
    }

    #[test]
    fn reservation_is_not_released_before_result() {
        let ledger = ExecutionLedger::default();
        let turn = TurnId::new();
        let tool = call("call-1", json!({"path":"a","content":"x"}));
        assert_eq!(ledger.replay_error(turn, &tool), None);
        assert_eq!(ledger.reserve(turn, &tool), Ok(()));
        assert_eq!(
            ledger.replay_error(turn, &tool),
            Some(ReservationError::AlreadyReserved)
        );
        assert_eq!(ledger.state(turn, &tool), Some(State::Started));
        assert_eq!(
            ledger.reserve(turn, &tool),
            Err(ReservationError::AlreadyReserved)
        );
    }

    #[test]
    fn completed_call_cannot_be_replayed() {
        let ledger = ExecutionLedger::default();
        let turn = TurnId::new();
        let tool = call("call-1", json!({"path":"a"}));
        ledger
            .reserve(turn, &tool)
            .expect("first call reservation succeeds");
        ledger.complete(turn, &tool, true);
        assert_eq!(ledger.state(turn, &tool), Some(State::Completed));
        assert_eq!(
            ledger.reserve(turn, &tool),
            Err(ReservationError::AlreadyReserved)
        );
    }

    #[test]
    fn reused_id_with_different_payload_is_rejected() {
        let ledger = ExecutionLedger::default();
        let turn = TurnId::new();
        let first = call("call-1", json!({"path":"a"}));
        let second = call("call-1", json!({"path":"b"}));
        ledger
            .reserve(turn, &first)
            .expect("first payload reservation succeeds");
        assert_eq!(
            ledger.replay_error(turn, &second),
            Some(ReservationError::IdentityConflict)
        );
        assert_eq!(
            ledger.reserve(turn, &second),
            Err(ReservationError::IdentityConflict)
        );
    }

    #[test]
    fn same_id_in_a_new_turn_is_a_new_logical_call() {
        let ledger = ExecutionLedger::default();
        let first_turn = TurnId::new();
        let second_turn = TurnId::new();
        let tool = call("tc_0", json!({"path":"a"}));
        ledger
            .reserve(first_turn, &tool)
            .expect("reservation in the first turn succeeds");
        assert_eq!(ledger.reserve(second_turn, &tool), Ok(()));
    }
}
