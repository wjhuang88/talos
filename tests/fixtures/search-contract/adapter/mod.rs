//! Private synthetic profile only. No guest loader or transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Missing,
    Conflict,
    Disabled,
    Digest,
    Version,
    Feature,
    Denied,
    Revoked,
    Cancelled,
    Deadline,
    Input,
    Replay,
    Budget,
    Output,
    Malformed,
    Correlation,
    Parse,
    Operation,
    Rows,
    StringLimit,
    UnsafeUrl,
    NoResults,
}
use Error::*;
#[derive(Clone, Copy)]
pub struct Offer {
    pub enabled: bool,
    pub pin: u8,
    pub major: u8,
    pub min: u8,
    pub max: u8,
    pub features: u8,
}
fn select(offers: &[Offer]) -> Result<u8, Error> {
    let offer = match offers {
        [] => return Err(Missing),
        [one] => one,
        _ => return Err(Conflict),
    };
    if !offer.enabled {
        return Err(Disabled);
    }
    if offer.pin != 17 {
        return Err(Digest);
    }
    if offer.major != 1 || offer.min > offer.max || offer.min > 2 {
        return Err(Version);
    }
    (0..=2)
        .rev()
        .find(|&v| (offer.min..=offer.max).contains(&v) && offer.features & (1 << v) != 0)
        .ok_or(Feature)
}
#[derive(Clone, Copy)]
pub enum Control {
    Fixture,
    Granted,
    Denied,
    Revoked,
    Cancelled,
}
pub struct Gate {
    pub state: Control,
    pub tick: u8,
}
impl Gate {
    fn check(&self) -> Result<(), Error> {
        match self.state {
            Control::Denied => Err(Denied),
            Control::Revoked => Err(Revoked),
            Control::Cancelled => Err(Cancelled),
            Control::Fixture | Control::Granted if self.tick >= 5 => Err(Deadline),
            _ => Ok(()),
        }
    }
}
/// A host stop wins over a concurrent guest failure without erasing its cause.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure<E> {
    Host(Error, Option<E>),
    Execution(E),
}

impl<E> From<Error> for Failure<E> {
    fn from(error: Error) -> Self {
        Self::Host(error, None)
    }
}

pub struct Invocation {
    remaining: u8,
    used: [bool; 256],
    pub reserved: usize,
    pub rejected_operations: usize,
}
pub struct RowsReply {
    pub minor: u8,
    pub titles: Vec<String>,
}
impl Invocation {
    pub fn new(remaining: u8) -> Self {
        Self {
            remaining,
            used: [false; 256],
            reserved: 0,
            rejected_operations: 0,
        }
    }
    pub fn parse(
        &mut self,
        offers: &[Offer],
        gate: &mut Gate,
        id: u8,
        body: &[u8],
        parser: impl FnOnce(&[u8]) -> Vec<u8>,
        after: impl FnOnce(&mut Gate),
    ) -> Result<RowsReply, Error> {
        use std::convert::Infallible;
        let run = |frame: &[u8]| Ok::<_, Infallible>(parser(frame));
        match self.try_parse(offers, gate, id, body, run, after) {
            Ok(rows) => Ok(rows),
            Err(Failure::Host(error, _)) => Err(error),
            Err(Failure::Execution(never)) => match never {},
        }
    }

    pub fn try_parse<E>(
        &mut self,
        offers: &[Offer],
        gate: &mut Gate,
        id: u8,
        body: &[u8],
        parser: impl FnOnce(&[u8]) -> Result<Vec<u8>, E>,
        after: impl FnOnce(&mut Gate),
    ) -> Result<RowsReply, Failure<E>> {
        let minor = select(offers)?;
        gate.check()?;
        if body.len() > 32 || !body.starts_with(b"DDG") || !body[3..].iter().all(|&b| b == b' ') {
            return Err(Input.into());
        }
        let used = &mut self.used[usize::from(id)];
        if *used {
            return Err(Replay.into());
        }
        self.remaining = self.remaining.checked_sub(1).ok_or(Budget)?;
        *used = true;
        self.reserved += 1;
        let mut frame = vec![1, minor, id, body.len() as u8];
        frame.extend_from_slice(body);
        let reply = parser(&frame);
        after(gate);
        if let Err(stop) = gate.check() {
            return Err(Failure::Host(stop, reply.err()));
        }
        let reply = reply.map_err(Failure::Execution)?;
        let result = decode(&reply, minor, id);
        if matches!(result, Err(Operation)) {
            self.rejected_operations += 1
        }
        result.map_err(Failure::from)
    }
}
fn byte(data: &mut &[u8]) -> Result<u8, Error> {
    let (n, rest) = data.split_first().ok_or(Malformed)?;
    *data = rest;
    Ok(*n)
}
fn take<'a>(data: &mut &'a [u8], n: u8) -> Result<&'a [u8], Error> {
    let (part, rest) = data.split_at_checked(usize::from(n)).ok_or(Malformed)?;
    *data = rest;
    Ok(part)
}
fn decode(mut data: &[u8], minor: u8, id: u8) -> Result<RowsReply, Error> {
    if data.len() > 65 {
        return Err(Output);
    }
    let header = take(&mut data, 4)?;
    if header[..2] != [1, minor] {
        return Err(Version);
    }
    if header[2] != id {
        return Err(Correlation);
    }
    match header[3] {
        0 => {}
        1 if data.is_empty() => return Err(Parse),
        2 if data.is_empty() => return Err(Operation),
        _ => return Err(Malformed),
    }
    let count = byte(&mut data)?;
    if count > 2 {
        return Err(Rows);
    }
    let mut titles = Vec::new();
    for _ in 0..count {
        let len = byte(&mut data)?;
        if len > 16 {
            return Err(StringLimit);
        }
        let title = take(&mut data, len)?;
        if title.is_empty() || !title.iter().all(u8::is_ascii_graphic) {
            return Err(Malformed);
        }
        let len = byte(&mut data)?;
        if take(&mut data, len)? != b"https://ddg.test/" {
            return Err(UnsafeUrl);
        }
        titles.push(
            std::str::from_utf8(title)
                .map_err(|_| Malformed)?
                .to_owned(),
        );
    }
    if !data.is_empty() {
        return Err(Malformed);
    }
    if titles.is_empty() {
        return Err(NoResults);
    }
    Ok(RowsReply { minor, titles })
}
