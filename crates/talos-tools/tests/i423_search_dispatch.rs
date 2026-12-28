//! Offline specification only. No production transport or network capability.
#[path = "../../../tests/fixtures/search-contract/mod.rs"]
mod contract;

use Event::*;
use Route::*;
use contract::model::{Control, DEFAULT, Error, Gate, Host};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Route {
    OriginGet,
    KeyedGet,
    PeerGet,
    PeerPost,
    PaidGet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Check(Route),
    Reserve,
    Resolve(Route),
    Connect,
    Send(Route),
    Parse(u8),
    CredentialQuery(Route),
}

#[derive(Clone, Copy)]
enum Change {
    Revoke,
    Cancel,
    Expire,
}

struct Invocation {
    grant: Option<u8>,
    revision: u8,
    cancelled: bool,
    now: u8,
    deadline: u8,
    left: u8,
    used: std::collections::HashSet<u8>,
    trace: Vec<Event>,
}

fn invocation() -> Invocation {
    Invocation {
        grant: Some(1),
        revision: 1,
        cancelled: false,
        now: 0,
        deadline: 5,
        left: 2,
        used: Default::default(),
        trace: vec![],
    }
}

impl Invocation {
    fn change(&mut self, change: Change) {
        match change {
            Change::Revoke => self.revision += 1,
            Change::Cancel => self.cancelled = true,
            Change::Expire => self.now = self.deadline,
        }
    }

    fn check(&mut self, route: Route) -> Result<(), Error> {
        self.trace.push(Check(route));
        if self.cancelled {
            return Err(Error::Cancelled);
        }
        if self.now >= self.deadline {
            return Err(Error::Deadline);
        }
        if self.grant.is_none() || !matches!(route, OriginGet | PeerGet | KeyedGet) {
            return Err(Error::Denied);
        }
        if self.grant != Some(self.revision) {
            return Err(Error::Revoked);
        }
        Ok(())
    }

    // Reserve CONNECT and send together. Interruptions never refund units.
    // Only the model exposes a checkpoint between CONNECT and application bytes.
    fn attempt(
        &mut self,
        route: Route,
        proxy: bool,
        interrupt: Option<(Event, Change)>,
    ) -> Result<(), Error> {
        self.check(route)?;
        self.left = self
            .left
            .checked_sub(if proxy { 2 } else { 1 })
            .ok_or(Error::Budget)?;
        self.trace.push(Reserve);
        for event in [
            Some(Resolve(route)),
            proxy.then_some(Connect),
            Some(Send(route)),
        ]
        .into_iter()
        .flatten()
        {
            if let Some((at, change)) = interrupt
                && event == at
            {
                self.change(change);
            }
            self.check(route)?;
            if event == Send(KeyedGet) {
                self.trace.push(CredentialQuery(route));
            }
            self.trace.push(event);
        }
        Ok(())
    }

    // Only a host-selected request can start a hop. Parser errors terminate the
    // operation before another candidate can be selected.
    fn search(&mut self, host: &mut Host, id: u8, mode: &str) -> Result<(), Error> {
        self.parse_hop(host, id, |req| contract::fake(req, mode))
    }

    fn parse_hop(
        &mut self,
        host: &mut Host,
        id: u8,
        parser: impl FnOnce(&[u8]) -> Vec<u8>,
    ) -> Result<(), Error> {
        if !self.used.insert(id) {
            return Err(Error::Replay);
        }
        self.attempt(OriginGet, false, None)?;
        let mut gate = Gate {
            state: Control::Granted,
            tick: 0,
            remaining: 1,
        };
        host.run(
            &[DEFAULT],
            &mut gate,
            id,
            b"DDG",
            |req| {
                self.trace.push(Parse(id));
                parser(req)
            },
            |_| {},
        )?;
        Ok(())
    }
}

const FIRST: [Event; 6] = [
    Check(OriginGet),
    Reserve,
    Check(OriginGet),
    Resolve(OriginGet),
    Check(OriginGet),
    Send(OriginGet),
];
const PEER: [Event; 6] = [
    Check(PeerGet),
    Reserve,
    Check(PeerGet),
    Resolve(PeerGet),
    Check(PeerGet),
    Send(PeerGet),
];

#[test]
fn positive_control_and_parser_corpus() {
    contract::replay(contract::fake);
    let mut run = invocation();
    run.attempt(OriginGet, false, None).unwrap();
    assert_eq!(run.trace, FIRST);
    assert_eq!(run.left, 1);
}

#[test]
fn no_resolution_without_current_authority() {
    let mut missing = invocation();
    missing.grant = None;
    let mut stale = invocation();
    stale.grant = Some(0);
    let mut cases = vec![(missing, Error::Denied), (stale, Error::Revoked)];
    for (change, error) in [
        (Change::Cancel, Error::Cancelled),
        (Change::Expire, Error::Deadline),
        (Change::Revoke, Error::Revoked),
    ] {
        let mut run = invocation();
        run.change(change);
        cases.push((run, error));
    }
    for (mut run, error) in cases {
        assert_eq!(run.attempt(OriginGet, true, None), Err(error));
        assert_eq!(run.trace, [Check(OriginGet)]);
        assert_eq!(run.left, 2);
    }
}

#[test]
fn interruption_at_each_boundary_preserves_prefix() {
    let expected = [
        Check(OriginGet),
        Reserve,
        Check(OriginGet),
        Resolve(OriginGet),
        Check(OriginGet),
        Connect,
        Check(OriginGet),
        Send(OriginGet),
    ];
    let mut control = invocation();
    control.attempt(OriginGet, true, None).unwrap();
    assert_eq!(control.trace, expected);
    assert_eq!(control.left, 0);
    for (change, error) in [
        (Change::Cancel, Error::Cancelled),
        (Change::Expire, Error::Deadline),
        (Change::Revoke, Error::Revoked),
    ] {
        for (at, len) in [(Resolve(OriginGet), 3), (Connect, 5), (Send(OriginGet), 7)] {
            let mut run = invocation();
            assert_eq!(run.attempt(OriginGet, true, Some((at, change))), Err(error));
            assert_eq!(run.trace, &expected[..len]);
            assert_eq!(run.left, 0);
        }
    }
}

#[test]
fn proxy_retry_and_direct_redirect_share_one_budget() {
    let mut run = invocation();
    run.left = 3;
    run.attempt(OriginGet, true, None).unwrap();
    assert_eq!(run.left, 1);
    let start = run.trace.len();
    assert_eq!(run.attempt(OriginGet, true, None), Err(Error::Budget));
    assert_eq!(&run.trace[start..], &[Check(OriginGet)]);
    assert_eq!(run.left, 1);
    run.now = 4;
    run.attempt(PeerGet, false, None).unwrap();
    assert_eq!(&run.trace[start + 1..], &PEER);
    assert_eq!(run.left, 0);
    assert_eq!(run.attempt(PeerGet, false, None), Err(Error::Budget));

    let mut late = invocation();
    late.left = 3;
    late.attempt(OriginGet, false, None).unwrap();
    late.now = 5;
    assert_eq!(late.attempt(PeerGet, true, None), Err(Error::Deadline));
    assert_eq!(late.left, 2);
    assert_eq!(late.trace, [&FIRST[..], &[Check(PeerGet)]].concat());
}

#[test]
fn retry_and_redirect_share_allowance_and_absolute_deadline() {
    for (route, second) in [(OriginGet, FIRST), (PeerGet, PEER)] {
        let mut run = invocation();
        run.attempt(OriginGet, false, None).unwrap();
        run.now = 4;
        run.attempt(route, false, None).unwrap();
        assert_eq!(run.attempt(PeerGet, false, None), Err(Error::Budget));
        assert_eq!(run.trace, [&FIRST[..], &second, &[Check(PeerGet)]].concat());
        assert_eq!(run.left, 0);
        let mut late = invocation();
        late.now = 4;
        late.attempt(OriginGet, false, None).unwrap();
        late.now = 5;
        assert_eq!(late.attempt(route, false, None), Err(Error::Deadline));
        assert_eq!(late.trace, [&FIRST[..], &[Check(route)]].concat());
    }
}

#[test]
fn redirect_rechecks_method_and_destination() {
    for route in [PeerPost, PaidGet] {
        let mut run = invocation();
        run.attempt(OriginGet, false, None).unwrap();
        assert_eq!(run.attempt(route, false, None), Err(Error::Denied));
        assert_eq!(run.trace, [&FIRST[..], &[Check(route)]].concat());
        assert_eq!(run.left, 1);
    }
}

#[test]
fn parser_errors_never_dispatch_a_fallback() {
    for (mode, error) in [
        ("truncated", Error::Malformed),
        ("operation", Error::Operation),
        ("parse", Error::Parse),
        ("mismatch", Error::Correlation),
    ] {
        let mut run = invocation();
        let mut host = Host::default();
        assert_eq!(run.search(&mut host, 7, mode), Err(error));
        assert_eq!(run.trace, [&FIRST[..], &[Parse(7)]].concat());
        assert_eq!(host.counts.calls, 1);
        assert_eq!(run.left, 1);
    }
}

#[test]
fn replay_cannot_start_another_hop() {
    let mut run = invocation();
    let mut host = Host::default();
    run.search(&mut host, 7, "normal").unwrap();
    assert_eq!(run.search(&mut host, 7, "normal"), Err(Error::Replay));
    assert_eq!(run.trace, [&FIRST[..], &[Parse(7)]].concat());
    assert_eq!(host.counts.calls, 1);
    assert_eq!(run.left, 1);
}

#[test]
fn revocation_between_hops_stops_reresolution() {
    for route in [OriginGet, PeerGet] {
        let mut run = invocation();
        run.attempt(OriginGet, false, None).unwrap();
        run.change(Change::Revoke);
        assert_eq!(run.attempt(route, false, None), Err(Error::Revoked));
        assert_eq!(run.trace, [&FIRST[..], &[Check(route)]].concat());
    }
}

#[test]
fn synthetic_credential_query_requires_host_authority() {
    let mut run = invocation();
    run.attempt(KeyedGet, false, None).unwrap();
    assert_eq!(
        run.trace,
        [
            Check(KeyedGet),
            Reserve,
            Check(KeyedGet),
            Resolve(KeyedGet),
            Check(KeyedGet),
            CredentialQuery(KeyedGet),
            Send(KeyedGet)
        ]
    );
    let mut denied = invocation();
    assert_eq!(
        denied.attempt(KeyedGet, false, Some((Send(KeyedGet), Change::Revoke))),
        Err(Error::Revoked)
    );
    assert_eq!(
        denied.trace,
        [
            Check(KeyedGet),
            Reserve,
            Check(KeyedGet),
            Resolve(KeyedGet),
            Check(KeyedGet)
        ]
    );
}

#[test]
fn suggested_paid_destination_is_not_a_host_plan() {
    let mut run = invocation();
    let result = run.parse_hop(&mut Host::default(), 7, |req| {
        let mut reply = contract::fake(req, "operation");
        reply.extend_from_slice(b"https://paid.invalid/search");
        reply
    });
    assert_eq!(result, Err(Error::Malformed));
    assert_eq!(run.trace, [&FIRST[..], &[Parse(7)]].concat());
    assert_eq!(run.left, 1);
}

#[test]
fn old_valid_reply_cannot_authorize_a_new_request() {
    let mut run = invocation();
    run.left = 3;
    let mut host = Host::default();
    let mut saved = Vec::new();
    run.parse_hop(&mut host, 7, |req| {
        saved = contract::fake(req, "normal");
        saved.clone()
    })
    .unwrap();
    assert_eq!(
        run.parse_hop(&mut host, 8, |_| saved),
        Err(Error::Correlation)
    );
    assert_eq!(
        run.trace,
        [&FIRST[..], &[Parse(7)], &FIRST, &[Parse(8)]].concat()
    );
    assert_eq!(run.left, 1);
}
