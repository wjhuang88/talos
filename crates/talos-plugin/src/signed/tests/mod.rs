//! Independent test producer. No keys, network or sibling checkout required.
use super::profile::{Envelope, canonical};
use super::*;
use crate::archive::tests::tbnd;
use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

mod discovery_tests;
mod download_tests;
mod metadata;
mod native_tests;
mod operations;
mod policy_tests;
mod review_tests;
mod uninstall_tests;

const ID: &str = "test-languages";
const V1: &str = "0.1.9";
const V2: &str = "0.1.10";
const FUTURE: &str = "2099-01-01T00:00:00Z";
const PAST: &str = "2001-01-01T00:00:00Z";
type Test<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn key() -> SigningKey {
    let mut seed = [0; 32];
    getrandom::fill(&mut seed).expect("test entropy");
    SigningKey::from_bytes(&seed)
}

fn public(key: &SigningKey) -> Value {
    json!({"keytype":"ed25519","scheme":"ed25519","keyval":{"public":hex::encode(key.verifying_key().as_bytes())}})
}

fn hash(value: &Value) -> String {
    digest(&canonical(value).expect("canonical test vector"))
}
fn key_id(key: &SigningKey) -> String {
    hash(&public(key))
}

fn sign(signed: &Value, keys: &[&SigningKey]) -> Vec<u8> {
    let payload = canonical(signed).expect("canonical role");
    let mut signatures: Vec<_> = keys
        .iter()
        .map(|k| json!({"keyid":key_id(k),"sig":hex::encode(k.sign(&payload).to_bytes())}))
        .collect();
    signatures.sort_by_key(|v| v["keyid"].to_string());
    canonical(&json!({"signatures":signatures,"signed":signed})).expect("canonical metadata")
}

fn link(version: u64, bytes: &[u8]) -> Value {
    json!({"version":version,"length":bytes.len(),"hashes":{"sha256":digest(bytes)}})
}

fn role(name: &str, version: u64) -> Value {
    json!({"_type":name,"version":version,"expires":FUTURE,"spec_version":"1.0.36"})
}

fn archive(version: &str) -> Test<Vec<u8>> {
    let wasm = module()?;
    let manifest = format!(
        r#"schema_version = 3
[bundle]
id = "{ID}"
version = "{version}"
host_protocol_min = 1
host_protocol_max = 1
[[components]]
id = "rust"
capability = "language.rust"
capability_version = "1.0.0"
carrier = "wasm"
abi = 2
target = "portable"
entry = "plugins/rust/provider.wasm"
size = {}
digest = "sha256:{}"
"#,
        wasm.len(),
        digest(&wasm)
    );
    Ok(tbnd(&manifest, &wasm))
}

fn module() -> Test<Vec<u8>> {
    let wasm = wat::parse_str(
        r#"(module
        (memory (export "memory") 1)
        (func (export "talos_language_abi_version") (result i32) i32.const 2)
        (func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)
        (func (export "talos_language_run") (param i32 i32) (result i64) i64.const 0))"#,
    )?;
    Ok(wasm)
}

struct Repo {
    _tmp: tempfile::TempDir,
    source: PathBuf,
    root: PathBuf,
    keys: [SigningKey; 4],
    pin: String,
    targets: Value,
}

impl Repo {
    fn new() -> Test<Self> {
        let tmp = tempfile::tempdir()?;
        #[cfg(not(windows))]
        let base = tmp.path().canonicalize()?;
        #[cfg(windows)]
        let base = tmp.path().to_path_buf();
        let mut repo = Self {
            _tmp: tmp,
            source: base.join("mirror"),
            root: base.join("store"),
            keys: [key(), key(), key(), key()],
            pin: String::new(),
            targets: json!({}),
        };
        fs::create_dir_all(repo.source.join("targets"))?;
        fs::create_dir_all(repo.source.join("metadata"))?;
        for v in [V1, V2] {
            repo.add(v, "portable", &archive(v)?)?;
        }
        let root = sign(&repo.root_role(1), &[&repo.keys[0]]);
        repo.pin = digest(&root);
        repo.write("1.root.json", &root)?;
        repo.chain(1, 1, 1)?;
        Ok(repo)
    }

    fn add(&mut self, v: &str, target: &str, bytes: &[u8]) -> Test<PathBuf> {
        self.add_for(ID, v, target, bytes)
    }

    fn add_for(&mut self, id: &str, v: &str, target: &str, bytes: &[u8]) -> Test<PathBuf> {
        let name = format!("{id}-{v}-{target}.tbnd");
        let path = self
            .source
            .join("targets")
            .join(format!("{}.{name}", digest(bytes)));
        fs::write(&path, bytes)?;
        self.targets[name] = json!({"length":bytes.len(),"hashes":{"sha256":digest(bytes)},
            "custom":{"schema_version":2,"bundle_id":id,"version":v,"target":target}});
        Ok(path)
    }

    fn root_role(&self, v: u64) -> Value {
        let mut root = role("root", v);
        root["consistent_snapshot"] = json!(true);
        for (name, key) in profile::ROLES.iter().zip(&self.keys) {
            root["keys"][key_id(key)] = public(key);
            root["roles"][*name] = json!({"keyids":[key_id(key)],"threshold":1});
        }
        root
    }

    fn metadata(&self, name: &str) -> PathBuf {
        self.source.join("metadata").join(name)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Test {
        fs::write(self.metadata(name), bytes)?;
        Ok(())
    }

    fn body(&self, name: &str) -> Test<Value> {
        let mut value: Value = serde_json::from_slice(&fs::read(self.metadata(name))?)?;
        Ok(value["signed"].take())
    }

    fn chain(&self, time: u64, snap: u64, index: u64) -> Test {
        let mut targets = role("targets", index);
        targets["targets"] = self.targets.clone();
        let bytes = sign(&targets, &[&self.keys[3]]);
        self.write(&format!("{index}.targets.json"), &bytes)?;
        let mut snapshot = role("snapshot", snap);
        snapshot["meta"]["targets.json"] = link(index, &bytes);
        let bytes = sign(&snapshot, &[&self.keys[2]]);
        self.write(&format!("{snap}.snapshot.json"), &bytes)?;
        let mut timestamp = role("timestamp", time);
        timestamp["meta"]["snapshot.json"] = link(snap, &bytes);
        self.write("timestamp.json", &sign(&timestamp, &[&self.keys[1]]))
    }

    fn request(&self, action: Action<'static>) -> Request<'_> {
        Request {
            root: &self.root,
            source: &self.source,
            id: ID,
            pin: &self.pin,
            action,
        }
    }
    fn base(&self) -> PathBuf {
        self.root.join(ID)
    }
    fn stored(&self, name: &str) -> Test<Value> {
        Ok(serde_json::from_slice(&fs::read(self.base().join(name))?)?)
    }
    fn inspect(&self, action: Action<'static>) -> Result<Preview<'_>> {
        verify(&self.request(action), ResolutionLimits::default(), || false)
    }
    fn approval(&self, action: Action<'static>) -> Result<String> {
        preview(&self.request(action), ResolutionLimits::default(), || false)?.approval_digest()
    }
    fn apply(&self, action: Action<'static>) -> Result<()> {
        apply(
            &self.request(action),
            &self.approval(action)?,
            ResolutionLimits::default(),
            || false,
        )
    }
    fn status(&self) -> Result<Status> {
        status(&self.root, ID, ResolutionLimits::default(), || false)
    }
}

#[test]
fn install_upgrade_idempotence_and_explicit_rollback() -> Test {
    let repo = Repo::new()?;
    assert_eq!(repo.status()?.eligibility, "unselected");
    let first = Action::Install(V1);
    let upgrade = Action::Install(V2);
    let inspected = repo.inspect(first)?;
    let original = inspected.approval_digest()?;
    let mut displayed: Value = serde_json::from_str(&serde_json::to_string_pretty(&inspected)?)?;
    displayed.sort_all_objects();
    assert_eq!(original, digest(&serde_json::to_vec(&displayed)?));
    assert_eq!(original, repo.approval(first)?);
    assert!(!repo.root.exists());
    repo.apply(first)?;
    assert_eq!(repo.status()?.eligibility, "eligible");
    assert!(matches!(
        apply(
            &repo.request(first),
            &original,
            ResolutionLimits::default(),
            || false
        ),
        Err(Error::Consent)
    ));
    repo.apply(upgrade)?;
    let old = repo.stored("selection.json")?;
    assert_eq!(old["previous"]["release"]["custom"]["version"], V1);
    repo.apply(upgrade)?;
    assert_eq!(old, repo.stored("selection.json")?);
    assert!(matches!(repo.apply(first), Err(Error::Downgrade)));
    repo.apply(Action::Rollback)?;
    let rolled = repo.stored("selection.json")?;
    assert!(rolled["previous"].is_null());
    assert_eq!(rolled["current"]["release"]["custom"]["version"], V1);
    assert!(matches!(
        repo.apply(Action::Rollback),
        Err(Error::Downgrade)
    ));
    Ok(())
}

#[test]
fn same_version_cannot_change_identity_or_replace_local_bytes() -> Test {
    let mut repo = Repo::new()?;
    repo.apply(Action::Install(V1))?;
    let selected = repo.stored("selection.json")?;
    let mut bytes = archive(V1)?;
    bytes.push(0);
    repo.add(V1, "portable", &bytes)?;
    repo.chain(2, 2, 2)?;
    assert!(matches!(
        repo.apply(Action::Install(V1)),
        Err(Error::Conflict)
    ));
    assert_eq!(repo.status()?.eligibility, "withdrawn");
    assert_eq!(selected, repo.stored("selection.json")?);
    let path = repo.base().join("versions").join(V1).join("bundle.tbnd");
    assert_eq!(fs::read(&path)?, archive(V1)?);
    fs::write(path, b"changed")?;
    assert!(matches!(repo.status(), Err(Error::Integrity)));
    Ok(())
}
