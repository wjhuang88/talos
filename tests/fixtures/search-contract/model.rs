//! I414 test model only. No I/O, production dispatch or loadable provider.
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Missing,
    Disabled,
    Conflict,
    Digest,
    Version,
    Feature,
    Denied,
    Revoked,
    Cancelled,
    Deadline,
    Budget,
    Input,
    Output,
    Rows,
    StringLimit,
    Malformed,
    UnsafeUrl,
    Operation,
    Correlation,
    Replay,
    NoResults,
    Parse,
}

pub const PIN: u8 = 17; // symbolic fixture identity, not an integrity check
#[derive(Clone, Copy)]
pub struct Offer {
    pub enabled: bool,
    pub digest: u8,
    pub major: u8,
    pub min: u8,
    pub max: u8,
    // bit n means the required row capability is available at minor n
    pub rows: u8,
}
pub const DEFAULT: Offer = Offer {
    enabled: true,
    digest: PIN,
    major: 1,
    min: 1,
    max: 3,
    rows: 0b110,
};

pub fn negotiate(offers: &[Offer]) -> Result<u8, Error> {
    let offer = match offers {
        [] => return Err(Error::Missing),
        [one] => one,
        _ => return Err(Error::Conflict),
    };
    if !offer.enabled {
        return Err(Error::Disabled);
    }
    if offer.digest != PIN {
        return Err(Error::Digest);
    }
    if offer.major != 1 || offer.min > offer.max || offer.min > 2 {
        return Err(Error::Version);
    }
    (offer.min..=offer.max.min(2))
        .rev()
        .find(|&n| offer.rows & (1 << n) != 0)
        .ok_or(Error::Feature)
}

#[derive(Clone, Copy, PartialEq, Eq)]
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
    pub remaining: u8,
}
impl Gate {
    fn check(&self) -> Result<(), Error> {
        match self.state {
            Control::Denied => Err(Error::Denied),
            Control::Revoked => Err(Error::Revoked),
            Control::Cancelled => Err(Error::Cancelled),
            _ if self.tick >= 5 => Err(Error::Deadline),
            _ => Ok(()),
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Counts {
    pub calls: usize,
    pub reserved: usize,
    pub external: usize,
}
#[derive(Default)]
pub struct Host {
    used: HashSet<u8>,
    pub counts: Counts,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Accepted {
    pub minor: u8,
    pub titles: Vec<String>,
}

// Request and reply use a private byte layout, not native Rust object layout.
const INPUT: usize = 32;
const OUTPUT: usize = 65;
const TITLE: usize = 16;
const ROWS: usize = 2;
impl Host {
    pub fn run(
        &mut self,
        offers: &[Offer],
        gate: &mut Gate,
        id: u8,
        body: &[u8],
        parser: impl FnOnce(&[u8]) -> Vec<u8>,
        after: impl FnOnce(&mut Gate),
    ) -> Result<Accepted, Error> {
        let minor = negotiate(offers)?;
        gate.check()?;
        if body.len() > INPUT {
            return Err(Error::Input);
        }
        if self.used.contains(&id) {
            return Err(Error::Replay);
        }
        gate.remaining = gate.remaining.checked_sub(1).ok_or(Error::Budget)?;
        self.used.insert(id);
        self.counts.reserved += 1;
        let mut request = vec![1, minor, id, body.len() as u8];
        request.extend_from_slice(body);
        self.counts.calls += 1;
        let reply = parser(&request);
        after(gate);
        gate.check()?;
        let result = decode(&reply, minor, id);
        if result == Err(Error::Operation) {
            // A prohibited guest request reached the host rejection point, never a socket.
            self.counts.external += 1;
        }
        result
    }
}

pub fn decode(reply: &[u8], minor: u8, id: u8) -> Result<Accepted, Error> {
    if reply.len() > OUTPUT {
        return Err(Error::Output);
    }
    let [major, version, token, tag, rest @ ..] = reply else {
        return Err(Error::Malformed);
    };
    if (*major, *version) != (1, minor) {
        return Err(Error::Version);
    }
    if *token != id {
        return Err(Error::Correlation);
    }
    match tag {
        1 if rest.is_empty() => return Err(Error::Parse),
        2 if rest.is_empty() => return Err(Error::Operation),
        0 => {}
        _ => return Err(Error::Malformed),
    }
    let (&count, mut data) = rest.split_first().ok_or(Error::Malformed)?;
    if usize::from(count) > ROWS {
        return Err(Error::Rows);
    }
    let mut titles = Vec::new();
    for _ in 0..count {
        let (&size, tail) = data.split_first().ok_or(Error::Malformed)?;
        if usize::from(size) > TITLE {
            return Err(Error::StringLimit);
        }
        let (title, tail) = tail
            .split_at_checked(usize::from(size))
            .ok_or(Error::Malformed)?;
        if title.is_empty() || !title.iter().all(|b| b.is_ascii_graphic()) {
            return Err(Error::Malformed);
        }
        // Only one fixed synthetic destination. Never interpret arbitrary URL syntax.
        let (&len, tail) = tail.split_first().ok_or(Error::Malformed)?;
        let (url, tail) = tail
            .split_at_checked(usize::from(len))
            .ok_or(Error::Malformed)?;
        if url != b"https://ddg.test/" {
            return Err(Error::UnsafeUrl);
        }
        titles.push(String::from_utf8(title.to_vec()).map_err(|_| Error::Malformed)?);
        data = tail;
    }
    if !data.is_empty() {
        return Err(Error::Malformed);
    }
    if titles.is_empty() {
        return Err(Error::NoResults);
    }
    Ok(Accepted { minor, titles })
}
