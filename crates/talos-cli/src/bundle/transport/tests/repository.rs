//! Small independent signed repositories for the loopback HTTPS tests.
use super::*;
use ed25519_dalek::{Signer, SigningKey};
use serde_json::json;

pub(super) fn canonical(mut body: Value) -> Vec<u8> {
    body.sort_all_objects();
    serde_json::to_vec(&body).expect("canonical fixture")
}

fn role(name: &str) -> Value {
    json!({"_type":name,"version":1,"expires":"2099-01-01T00:00:00Z","spec_version":"1.0.36"})
}

pub(in crate::bundle) fn language_file(lang: &str, version: &str) -> Vec<u8> {
    language_file_with_tables(lang, version, "")
}

pub(in crate::bundle) fn language_file_with_tables(
    lang: &str,
    version: &str,
    tables: &str,
) -> Vec<u8> {
    let body = json!({"Result":[{"name":lang,"file":"sample","kind":"fn","line":1}]}).to_string();
    let wasm = wat::parse_str(format!(
        r#"(module
        (memory (export "memory") 1) {tables}
        (data (i32.const 0) {body:?})
        (func (export "talos_language_abi_version") (result i32) i32.const 2)
        (func (export "talos_language_alloc") (param i32) (result i32) i32.const 1024)
        (func (export "talos_language_run") (param i32 i32) (result i64) i64.const {}))"#,
        body.len()
    ))
    .expect("fixture");
    let mut manifest = format!(
        r#"schema_version = 3
[bundle]
id = "talos-language-{lang}"
version = "{version}"
host_protocol_min = 1
host_protocol_max = 1
[[components]]
id = "talos-language-{lang}"
capability = "language.{lang}"
capability_version = "1.0.0"
carrier = "wasm"
abi = 2
target = "portable"
entry = "plugins/talos-language-{lang}/provider.wasm"
size = {}
digest = "sha256:{}"
"#,
        wasm.len(),
        hash(&wasm)
    );
    let mut plain = vec![];
    for entry in ["license", "third-party-notices.txt"] {
        plain.extend_from_slice(entry.as_bytes());
        manifest.push_str(&format!(
            "[[assets]]\nentry = \"assets/{entry}\"\nsize = {}\ndigest = \"sha256:{}\"\n",
            entry.len(),
            hash(entry.as_bytes())
        ));
    }
    plain.extend_from_slice(&wasm);
    // A single raw block in a standard Zstandard frame.
    let n = plain.len() as u32;
    let mut wire = b"TBND".to_vec();
    for size in [1, manifest.len() as u32, n + 13] {
        wire.extend(size.to_le_bytes());
    }
    wire.extend(manifest.as_bytes());
    wire.extend([0x28, 0xb5, 0x2f, 0xfd, 0x80, 56]);
    wire.extend(n.to_le_bytes());
    wire.extend(&((n << 3) | 1).to_le_bytes()[..3]);
    wire.extend(plain);
    wire
}

pub(super) fn create<const N: usize>(lang: &str, versions: [&str; N]) -> Files {
    let mut root = role("root");
    root["consistent_snapshot"] = json!(true);
    let keys=["root","timestamp","snapshot","targets"].map(|name|{
        let mut seed=[0;32];
        getrandom::fill(&mut seed).expect("test entropy");
        let key=SigningKey::from_bytes(&seed);
        let public=json!({"keytype":"ed25519","scheme":"ed25519","keyval":{"public":hex::encode(key.verifying_key().to_bytes())}});
        let id=hash(&canonical(public.clone()));
        root["keys"][&id]=public;
        root["roles"][name]=json!({"keyids":[id],"threshold":1});
        (key,id)
    });
    let sign = |index: usize, body: Value| {
        let (key, id) = &keys[index];
        let sig = key.sign(&canonical(body.clone()));
        canonical(
            json!({"signed":body,"signatures":[{"keyid":id,"sig":hex::encode(sig.to_bytes())}]}),
        )
    };
    let mut files = Files::new();
    files.insert("metadata/1.root.json".into(), sign(0, root));
    let mut targets = role("targets");
    targets["targets"] = json!({});
    let id = format!("talos-language-{lang}");
    for v in versions {
        let bytes = language_file(lang, v);
        let name = format!("{id}-{v}-portable.tbnd");
        let sha = hash(&bytes);
        targets["targets"][&name] = json!({"length":bytes.len(),"hashes":{"sha256":sha},
            "custom":{"bundle_id":id,"schema_version":2,"target":"portable","version":v}});
        files.insert(format!("targets/{sha}.{name}"), bytes);
    }
    let mut child = sign(3, targets);
    for (index, name, link) in [
        (2, "snapshot", "targets.json"),
        (1, "timestamp", "snapshot.json"),
    ] {
        let mut body = role(name);
        body["meta"][link] =
            json!({"version":1,"length":child.len(),"hashes":{"sha256":hash(&child)}});
        files.insert(format!("metadata/1.{link}"), child);
        child = sign(index, body);
    }
    files.insert("metadata/timestamp.json".into(), child);
    files
}
