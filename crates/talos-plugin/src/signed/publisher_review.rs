//! Offline maintainer review for the two initial developer previews (ADR-150).
//! No installed client reads this journal. A grant only permits release review.

use super::{
    Error, Guard, Result, decode, digest,
    download::Language,
    guarded, local,
    profile::{Envelope, Role, SignatureEntry, canonical, fixed},
    valid_hash,
};
use crate::ResolutionLimits;
use ed25519_dalek::Signature;
use jiff::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

const CHALLENGE_SECONDS: i64 = 1_800;
const MAX_GRANT_SECONDS: i64 = 30 * 86_400;
const ROOT_LIMIT: usize = 16 * 1024;
const PROOF_LIMIT: usize = 4 * 1024;
const RECORD_LIMIT: usize = 2 * ROOT_LIMIT + PROOF_LIMIT;
// Allow 32 initial or expired challenges per ID. Always leave space for both
// proofs, grants and revocations. A full journal needs manual recovery review.
const CHALLENGES: usize = 32;
const MAX_RECORDS: usize = 2 * (CHALLENGES + 3);

/// An operator action on one reserved Bundle ID. Inputs are public material only.
#[derive(Clone, Copy)]
pub enum Operation<'a> {
    /// Issue a challenge after independently authenticating the account and origin.
    Challenge {
        /// Absolute path to the canonical, self-signed initial root.
        root: &'a Path,
        /// Independently authenticated SHA-256 of the complete root file.
        pin: &'a str,
    },
    /// Verify one canonical detached proof from an absolute path.
    Prove(&'a Path),
    /// Record a separate maintainer decision for this exact preview application.
    Grant {
        /// Exclusive deadline in UTC Unix seconds.
        expires_at: i64,
        /// SHA-256 of the separately retained decision evidence.
        evidence: &'a str,
    },
    /// Permanently close this application with a separate decision evidence digest.
    Revoke(&'a str),
    /// Check the current state and time without accepting an update.
    Status,
}

#[derive(Serialize, JsonSchema)]
struct Challenge {
    purpose: &'static str,
    audience: &'static str,
    applicant: &'static str,
    repository_id: u64,
    origin: &'static str,
    bundle_id: &'static str,
    initial_root_sha256: String,
    current_root_version: u64,
    current_root_sha256: String,
    issued_at: i64,
    expires_at: i64,
    nonce: String,
}

impl Challenge {
    fn message(&self) -> Result<Vec<u8>> {
        let mut bytes = b"TALOS-PREVIEW-PUBLISHER-V1\n".to_vec();
        bytes.extend(canonical(self)?);
        Ok(bytes)
    }
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Proof {
    bundle_id: String,
    root_sha256: String,
    challenge_sha256: String,
    signatures: Vec<SignatureEntry>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Record {
    previous: String,
    bundle_id: String,
    at: i64,
    change: Change,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum Change {
    Challenge { root: String, nonce: String },
    Proof { proof: Proof },
    Grant { expires_at: i64, evidence: String },
    Revoke { evidence: String },
}

struct Application {
    root: Envelope,
    challenge: Challenge,
    attempts: usize,
    phase: Phase,
}

enum Phase {
    Pending,
    Verified,
    Granted { expires_at: i64, evidence: String },
    Revoked(String),
}

impl Application {
    fn start(id: &'static str, root: &str, nonce: &str, at: i64) -> Result<Self> {
        let pin = digest(root.as_bytes());
        if root.len() > ROOT_LIMIT || !valid_hash(nonce) {
            return Err(Error::Profile);
        }
        let root = Envelope::parse(root.as_bytes(), "root")?;
        let Role::Root { roles, .. } = &root.signed.role else {
            return Err(Error::Key);
        };
        if root.signed.version != 1 {
            return Err(Error::Pin);
        }
        for (role, authority) in roles {
            let policy = match role.as_str() {
                "root" | "targets" => (2, 3),
                "snapshot" | "timestamp" => (1, 1),
                _ => return Err(Error::Key),
            };
            if (authority.threshold, authority.keyids.len()) != policy {
                return Err(Error::Key);
            }
        }
        root.strict(&root, None, false)?;
        let expires_at = at.checked_add(CHALLENGE_SECONDS).ok_or(Error::Expired)?;
        if root.expiry()?.as_second() < expires_at {
            return Err(Error::Expired);
        }
        let challenge = Challenge {
            purpose: "language-developer-preview",
            audience: "Talos",
            applicant: "github:user:6157210",
            repository_id: 1492908369,
            origin: "https://github.com/wjhuang88/talos-plugins/releases/download/",
            bundle_id: id,
            initial_root_sha256: pin.clone(),
            current_root_version: 1,
            current_root_sha256: pin,
            issued_at: at,
            expires_at,
            nonce: nonce.to_owned(),
        };
        Ok(Self {
            root,
            challenge,
            attempts: 1,
            phase: Phase::Pending,
        })
    }

    fn verify(&self, proof: &Proof, at: i64) -> Result<()> {
        let Role::Root { keys, .. } = &self.root.signed.role else {
            return Err(Error::Key);
        };
        if !matches!(self.phase, Phase::Pending) {
            return Err(Error::Replay);
        }
        if at < self.challenge.issued_at || at >= self.challenge.expires_at {
            return Err(Error::Expired);
        }
        let message = self.challenge.message()?;
        let sigs = &proof.signatures;
        if proof.bundle_id != self.challenge.bundle_id
            || proof.root_sha256 != self.challenge.initial_root_sha256
            || proof.challenge_sha256 != digest(&message)
            || !(2..=3).contains(&sigs.len())
            || !sigs.windows(2).all(|p| p[0].keyid < p[1].keyid)
        {
            return Err(Error::Signature);
        }
        let ids: Vec<_> = sigs.iter().map(|s| s.keyid.clone()).collect();
        self.root
            .check_target_signers(&ids)
            .map_err(|_| Error::Signature)?;
        for entry in sigs {
            let key = keys
                .get(&entry.keyid)
                .ok_or(Error::Key)?
                .verifier(&entry.keyid)?;
            key.verify_strict(&message, &Signature::from_bytes(&fixed(&entry.sig)?))
                .map_err(|_| Error::Signature)?;
        }
        Ok(())
    }
}

struct Journal {
    head: String,
    at: i64,
    entries: BTreeMap<&'static str, Application>,
}

fn evidence_pin(pin: &str) -> Result<()> {
    if !valid_hash(pin) || pin.bytes().all(|b| b == b'0') {
        return Err(Error::Consent);
    }
    Ok(())
}

impl Journal {
    // Reapply every event under the same rules as a new submission. The operator
    // supplies one independent chain head for *both* IDs, including status reads.
    fn apply(&mut self, record: &Record, bytes: &[u8]) -> Result<()> {
        if record.previous != self.head || record.at < self.at {
            return Err(Error::Replay);
        }
        let id = Language::for_id(&record.bundle_id)?.id();
        let at = record.at;
        match &record.change {
            Change::Challenge { root, nonce } => {
                let mut app = Application::start(id, root, nonce, at)?;
                let Role::Root { keys, .. } = &app.root.signed.role else {
                    return Err(Error::Key);
                };
                for (&other_id, other) in &self.entries {
                    if id == other_id {
                        if !matches!(other.phase, Phase::Pending)
                            || at < other.challenge.expires_at
                            || app.challenge.initial_root_sha256
                                != other.challenge.initial_root_sha256
                            || app.challenge.nonce == other.challenge.nonce
                            || other.attempts >= CHALLENGES
                        {
                            return Err(Error::Conflict);
                        }
                        app.attempts += other.attempts;
                    } else if let Role::Root { keys: assigned, .. } = &other.root.signed.role
                        && keys.keys().any(|key| assigned.contains_key(key))
                    {
                        return Err(Error::Key);
                    }
                }
                self.entries.insert(id, app);
            }
            Change::Proof { proof } => {
                let app = self.entries.get_mut(id).ok_or(Error::State)?;
                app.verify(proof, at)?;
                app.phase = Phase::Verified;
            }
            Change::Grant {
                expires_at,
                evidence,
            } => {
                let app = self.entries.get_mut(id).ok_or(Error::State)?;
                evidence_pin(evidence)?;
                if !matches!(app.phase, Phase::Verified) {
                    return Err(Error::Conflict);
                }
                if *expires_at <= at
                    || *expires_at > at.saturating_add(MAX_GRANT_SECONDS)
                    || *expires_at > app.root.expiry()?.as_second()
                {
                    return Err(Error::Expired);
                }
                app.phase = Phase::Granted {
                    expires_at: *expires_at,
                    evidence: evidence.clone(),
                };
            }
            Change::Revoke { evidence } => {
                let app = self.entries.get_mut(id).ok_or(Error::State)?;
                evidence_pin(evidence)?;
                if !matches!(app.phase, Phase::Verified | Phase::Granted { .. }) {
                    return Err(Error::Conflict);
                }
                app.phase = Phase::Revoked(evidence.clone());
            }
        }
        self.at = at;
        self.head = digest(bytes);
        Ok(())
    }

    fn receipt(&self, id: &str, now: i64) -> Result<Vec<u8>> {
        if now < self.at {
            return Err(Error::Replay);
        }
        let app = self.entries.get(id).ok_or(Error::State)?;
        let (status, expires_at, evidence) = match &app.phase {
            Phase::Pending => ("pending", Some(app.challenge.expires_at), None),
            Phase::Verified => ("verified", Some(app.root.expiry()?.as_second()), None),
            Phase::Granted {
                expires_at,
                evidence,
            } => ("granted", Some(*expires_at), Some(evidence)),
            Phase::Revoked(evidence) => ("revoked", None, Some(evidence)),
        };
        let status = if expires_at.is_some_and(|expiry| now >= expiry) {
            "expired"
        } else {
            status
        };
        canonical(&Receipt {
            head: &self.head,
            status,
            expires_at,
            evidence_sha256: evidence.map(String::as_str),
            challenge: &app.challenge,
            challenge_sha256: digest(&app.challenge.message()?),
        })
    }
}

#[derive(Serialize, JsonSchema)]
struct Receipt<'a> {
    head: &'a str,
    status: &'a str,
    expires_at: Option<i64>,
    evidence_sha256: Option<&'a str>,
    challenge: &'a Challenge,
    challenge_sha256: String,
}

fn read_input(dir: &Path, file: &Path, limit: usize, guard: &Guard<'_>) -> Result<Vec<u8>> {
    local::absolute(file)?;
    let parent = file.parent().ok_or(Error::Path)?;
    local::paths(parent, dir)?;
    local::read(file, limit, guard)
}

fn read_journal(dir: &Path, guard: &Guard<'_>) -> Result<(Journal, usize)> {
    let mut journal = Journal {
        head: "empty".into(),
        at: 0,
        entries: BTreeMap::new(),
    };
    let mut count = 0;
    for entry in fs::read_dir(dir)? {
        guard.check()?;
        if entry?.file_name() != "review.lock" {
            count += 1;
            if count > MAX_RECORDS {
                return Err(Error::Limit);
            }
        }
    }
    // Count every directory entry and require exactly this contiguous sequence.
    for i in 1..=count {
        let path = dir.join(format!("{i:04}.json"));
        let bytes = local::read(&path, RECORD_LIMIT, guard)?;
        let record: Record = decode(&bytes)?;
        if canonical(&record)? != bytes {
            return Err(Error::State);
        }
        journal.apply(&record, &bytes)?;
    }
    Ok((journal, count))
}

/// Check the latest independent journal digest and perform a single offline action.
///
/// Supply "empty" only for the first challenge in a new private directory.
/// Retain the returned canonical JSON receipt separately. The returned head
/// covers both languages. Treat an interrupted write as an uncertain outcome.
pub fn review(dir: &Path, head: &str, id: &str, operation: Operation<'_>) -> Result<Vec<u8>> {
    review_at(dir, head, id, operation, || Timestamp::now().as_second())
}

pub(super) fn review_at(
    dir: &Path,
    head: &str,
    id: &str,
    operation: Operation<'_>,
    clock: impl Fn() -> i64,
) -> Result<Vec<u8>> {
    guarded(
        ResolutionLimits::default(),
        || false,
        |guard| {
            Language::for_id(id)?;
            local::canonical_directory(dir)?;
            if !local::dir(dir, true)? {
                return Err(Error::Path);
            }
            let lock = dir.join("review.lock");
            if head == "empty"
                && matches!(operation, Operation::Challenge { .. })
                && !local::file(&lock)?
            {
                local::write(&lock, &[], guard)?;
            }
            let _writer = local::exclusive_lock(&lock)?;
            if fs::metadata(&lock)?.len() != 0 {
                return Err(Error::State);
            }
            let (mut journal, count) = read_journal(dir, guard)?;
            guard.check()?;
            if head != journal.head || clock() < journal.at {
                return Err(Error::Replay);
            }
            if let Operation::Grant { evidence, .. } | Operation::Revoke(evidence) = operation {
                evidence_pin(evidence)?;
            }
            let change = match operation {
                Operation::Status => return journal.receipt(id, clock()),
                Operation::Challenge { root, pin } => {
                    let bytes = read_input(dir, root, ROOT_LIMIT, guard)?;
                    if digest(&bytes) != pin {
                        return Err(Error::Pin);
                    }
                    let mut random = [0; 32];
                    getrandom::fill(&mut random).map_err(|_| Error::Dependency)?;
                    Change::Challenge {
                        root: String::from_utf8(bytes).map_err(|_| Error::Profile)?,
                        nonce: hex::encode(random),
                    }
                }
                Operation::Prove(path) => {
                    let bytes = read_input(dir, path, PROOF_LIMIT, guard)?;
                    let proof = decode(&bytes)?;
                    if canonical(&proof)? != bytes {
                        return Err(Error::Profile);
                    }
                    Change::Proof { proof }
                }
                Operation::Grant {
                    expires_at,
                    evidence,
                } => Change::Grant {
                    expires_at,
                    evidence: evidence.to_owned(),
                },
                Operation::Revoke(evidence) => Change::Revoke {
                    evidence: evidence.to_owned(),
                },
            };
            let record = Record {
                previous: head.to_owned(),
                bundle_id: id.to_owned(),
                at: clock(),
                change,
            };
            let bytes = canonical(&record)?;
            if bytes.len() > RECORD_LIMIT || count >= MAX_RECORDS {
                return Err(Error::Limit);
            }
            journal.apply(&record, &bytes)?;
            let commit = clock();
            if commit < record.at {
                return Err(Error::Replay);
            }
            let app = journal.entries.get(id).ok_or(Error::State)?;
            match operation {
                Operation::Challenge { .. } | Operation::Prove(_)
                    if commit >= app.challenge.expires_at =>
                {
                    return Err(Error::Expired);
                }
                Operation::Grant { expires_at, .. } if commit >= expires_at => {
                    return Err(Error::Expired);
                }
                _ => {}
            }
            let path = dir.join(format!("{:04}.json", count + 1));
            local::write(&path, &bytes, guard)?;
            #[cfg(unix)]
            fs::File::open(dir)?.sync_all()?;
            if local::read(&path, RECORD_LIMIT, guard)? != bytes {
                return Err(Error::State);
            }
            journal.receipt(id, clock())
        },
    )
}
