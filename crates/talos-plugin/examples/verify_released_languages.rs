//! Offline maintainer acceptance for two reviewed 0.3.0 previews (ADR-151).
//! Invoke through scripts/validate_released_languages.sh in a trusted checkout.

use jiff::Timestamp;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::Read,
    path::{Component, Path, PathBuf},
};
use talos_plugin::{
    ResolutionLimits,
    archive::PortableArchive,
    signed::{self, discovery::Exclusion, download::Language, policy, session},
};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const VERSION: &str = "0.3.0";

// Full public file pins from talos-plugins at ef1a2b45, docs/releases/language-0.3.0.md.
// The operator independently checks both grants, initial roots and withdrawal status.
struct Release {
    language: Language,
    id: u64,
    root: &'static str,
    timestamp: &'static str,
    snapshot: &'static str,
    targets: (u64, &'static str),
    archive: (u64, &'static str),
    module: &'static str,
}

const RUST: Release = Release {
    language: Language::Rust,
    id: 490553890,
    root: "4fafb8ce84db659168b8f0ea69049ffc157a47dab3c9cb0e343ebe3b4443fec9",
    timestamp: "ae4388fbf774cb7622ddf95c589a2db66c5954633c49bd85ac96b5c1c1d414d9",
    snapshot: "bcff1be61d0ddffbca1bac88309a61e45942d69f9499ae4660a142a0540ea03b",
    targets: (
        803,
        "a5495e5b4629eaec4ca7fb09e4b7acfb373b6a12aa0fc53928645c26151644d3",
    ),
    archive: (
        535922,
        "c1c3d33fd89709ded2a67e18caf2bff66b175f92565afb18e58c6dac91e28210",
    ),
    module: "9fc56d315df56ca4a26eddce40ed24ad97cfc559ef656d70070c95ba26531fd5",
};

const PYTHON: Release = Release {
    language: Language::Python,
    id: 490556453,
    root: "ff2ad26832da95a882287914348324686770e66d8058a53f84cd75306a332c58",
    timestamp: "6e3c6fb8784b7aff6fd9aba3de19cbd171ea145f3f8d8735d69728a71cc9bed6",
    snapshot: "48fc3f28411f88819e6121e147e2f8057b6e46f8a2b308de730412f8350c535a",
    targets: (
        807,
        "d92c0a03593959709dbcb7cfa93b683fc3d1c1d024edfa6293943933f439c25b",
    ),
    archive: (
        430942,
        "fb58f4a4f41b1cdb7b45379abe00cfcd1ad79979577e21f7a0a074a67d9ef645",
    ),
    module: "ecb167f943fb30997eff752d97341225f11021fab396c96bdcd51f9f1a1932ef",
};

fn valid_time(now: i64) -> bool {
    // Later publication through (exclusive) 2027-01-19 14:10:00 UTC.
    (1_797_815_002..1_800_367_800).contains(&now)
}

fn expired() -> bool {
    !valid_time(Timestamp::now().as_second())
}

fn inventory(dir: &Path, names: &[&str]) -> Result {
    if !dir.is_absolute() {
        return Err("expected an absolute input directory".into());
    }
    // Check bare components in order. A trailing slash can otherwise hide a link.
    let mut path = PathBuf::new();
    for part in dir.components() {
        if matches!(part, Component::ParentDir | Component::CurDir) {
            return Err("unexpected directory traversal".into());
        }
        path.push(part);
        if !matches!(part, Component::Prefix(_)) && !fs::symlink_metadata(&path)?.is_dir() {
            return Err("expected link-free directories".into());
        }
    }
    let mut missing = names.to_vec();
    for entry in fs::read_dir(dir)? {
        let name = entry?.file_name();
        let pos = missing
            .iter()
            .position(|n| name == *n)
            .ok_or("unexpected entry")?;
        missing.swap_remove(pos);
    }
    if !missing.is_empty() {
        return Err("incomplete public release set".into());
    }
    Ok(())
}

fn pinned(path: &Path, bytes: u64, digest: &str) -> Result<Vec<u8>> {
    let info = fs::symlink_metadata(path)?;
    if !info.is_file() || info.len() != bytes {
        return Err("unexpected file type or length".into());
    }
    #[cfg(unix)]
    if std::os::unix::fs::MetadataExt::nlink(&info) != 1 {
        return Err("linked public input".into());
    }
    let mut data = Vec::new();
    fs::File::open(path)?
        .take(bytes + 1)
        .read_to_end(&mut data)?;
    if data.len() as u64 != bytes || hex::encode(Sha256::digest(&data)) != digest {
        return Err("public file changed".into());
    }
    Ok(data)
}

impl Release {
    fn stage(&self, pair: &Path, repository: &Path) -> Result<Vec<u8>> {
        let dir = pair.join(self.language.name());
        let archive_name = format!(
            "{}.{}-{VERSION}-portable.tbnd",
            self.archive.1,
            self.language.id()
        );
        let metadata = [
            ("1.root.json", (2829, self.root)),
            ("timestamp.json", (469, self.timestamp)),
            ("1.snapshot.json", (467, self.snapshot)),
            ("1.targets.json", self.targets),
        ];
        let mut names = metadata.map(|(name, _)| name).to_vec();
        names.push(&archive_name);
        inventory(&dir, &names)?;
        fs::create_dir(repository)?;
        let meta = repository.join("metadata");
        fs::create_dir(&meta)?;
        for (name, (size, sha)) in metadata {
            fs::write(meta.join(name), pinned(&dir.join(name), size, sha)?)?;
        }
        let bytes = pinned(&dir.join(&archive_name), self.archive.0, self.archive.1)?;
        let targets = repository.join("targets");
        fs::create_dir(&targets)?;
        fs::write(targets.join(archive_name), &bytes)?;
        Ok(bytes)
    }

    fn request<'a>(&self, root: &'a Path, source: &'a Path) -> signed::Request<'a> {
        signed::Request {
            root,
            source,
            id: self.language.id(),
            pin: self.root,
            action: signed::Action::Install(VERSION),
        }
    }

    fn module_bytes(&self, bytes: &[u8]) -> Result<Vec<u8>> {
        let archive = PortableArchive::read(bytes)?;
        let mut components = archive.components();
        let guest = components.next().ok_or("missing guest")?;
        if components.next().is_some()
            || archive.id() != self.language.id()
            || archive.version() != VERSION
            || guest.id != self.language.id()
            || guest.language != self.language.name()
            || guest.abi != 2
            || hex::encode(Sha256::digest(guest.bytes)) != self.module
        {
            return Err("unexpected language module".into());
        }
        Ok(guest.bytes.to_vec())
    }

    // Only the older host tests consume these schema 1 fixtures. Never use an
    // archive path as a filename or reload one of these files as a managed guest.
    fn fixture(&self, fixtures: &Path, wasm: &[u8]) -> Result {
        let language = self.language.name();
        let dir = fixtures.join(language);
        fs::create_dir(&dir)?;
        let identity = format!(
            "name = \"{}\"\nversion = \"{VERSION}\"\ncarrier = \"wasm\"\nartifact = \"provider.wasm\"\n",
            self.language.id()
        );
        let provider = format!(
            "\n[language_provider]\nlanguage = \"{language}\"\nartifact = \"provider.wasm\"\n"
        );
        let manifest = format!(
            "schema_version = 1\n\n[bundle]\n{identity}digest = \"sha256:{}\"\n{provider}",
            self.module
        );
        fs::write(dir.join("manifest.toml"), manifest)?;
        fs::write(
            dir.join("talos-plugin.toml"),
            format!("[plugin]\n{identity}{provider}"),
        )?;
        fs::write(dir.join("provider.wasm"), wasm)?;
        Ok(())
    }
}

fn check_call(binding: &session::Binding, source: &str, expected: &str) -> Result {
    if expired() {
        return Err("review expired".into());
    }
    let result = binding
        .context()
        .with_symbols(|provider| {
            provider.list_symbols(
                binding.language().name(),
                source,
                "review",
                Some("function"),
            )
        })
        .ok_or("expected live binding")??;
    if !binding.is_initialized()
        || result.len() != 1
        || result[0].name != expected
        || result[0].file != "review"
    {
        return Err("unexpected managed symbol result".into());
    }
    Ok(())
}

fn select(root: &Path, release: &Release) -> Result<String> {
    let preview = session::preview(root, release.language, ResolutionLimits::default(), expired)?;
    // Match the host's installed identity against the independently reviewed release.
    let receipt = serde_json::to_value(&preview)?;
    if receipt["initial_root_sha256"] != release.root
        || receipt["archive_sha256"] != release.archive.1
        || receipt["archive_bytes"] != release.archive.0
        || receipt["module_sha256"] != release.module
        || receipt["bundle_id"] != release.language.id()
        || receipt["version"] != VERSION
    {
        return Err("installed identity differs from the reviewed release".into());
    }
    Ok(preview.approval_digest()?)
}

fn sessions(root: &Path) -> Result {
    let limits = ResolutionLimits::default();
    let rust = select(root, &RUST)?;
    let python = select(root, &PYTHON)?;
    let choices = [
        (Language::Rust, rust.as_str()),
        (Language::Python, python.as_str()),
    ];
    let bindings =
        session::bind_deferred(root, &choices, &[], Default::default(), limits, expired)?;
    if bindings.len() != 2
        || bindings
            .iter()
            .any(|b| b.is_initialized() || b.from_saved_choice() || b.version() != VERSION)
    {
        return Err("expected two deferred session choices".into());
    }
    let owner = |lang| {
        bindings
            .iter()
            .find(|b| b.language() == lang)
            .ok_or("missing binding")
    };
    let rs = owner(Language::Rust)?;
    let py = owner(Language::Python)?;
    check_call(rs, "fn first() {}", "first")?;
    if py.is_initialized() {
        return Err("premature Python initialization".into());
    }
    check_call(py, "def second():\n    pass\n", "second")?;

    // A disable followed by a clear still retires Rust. Python must keep working.
    let retained = rs.context();
    for exclusion in [Some(Exclusion::Disabled), None] {
        let change = policy::Request {
            root,
            id: Language::Rust.id(),
            exclusion,
        };
        let approval = policy::preview(&change, limits, expired)?.approval_digest()?;
        policy::apply(&change, &approval, limits, expired)?;
    }
    if retained
        .with_symbols(|p| p.list_symbols("rust", "fn old() {}", "review", None))
        .is_some()
        || rs.is_active()
        || select(root, &RUST)? == rust
    {
        return Err("revoked Rust choice survived".into());
    }
    check_call(py, "def third():\n    pass\n", "third")?;
    let retained = py.context();
    py.stop();
    if retained.with_symbols(|_| ()).is_some() || py.is_active() {
        return Err("stopped Python choice survived".into());
    }
    Ok(())
}

fn run(pair: &Path, output: &Path) -> Result {
    if expired() || !cfg!(unix) {
        return Err("requires current preview review and Unix file link checks".into());
    }
    inventory(pair, &["rust", "python"])?;
    let parent = output.parent().ok_or("missing scratch parent")?;
    if !output.is_absolute() || parent.canonicalize()? != parent || parent.starts_with(pair) {
        return Err("expected a separate scratch directory".into());
    }
    #[cfg(unix)]
    if std::os::unix::fs::MetadataExt::mode(&parent.metadata()?) & 0o077 != 0 {
        return Err("expected a private scratch parent".into());
    }
    fs::create_dir(output)?;
    let work = tempfile::tempdir_in(output)?;
    let root = work.path().join("store");
    let rust = work.path().join("rust");
    let python = work.path().join("python");
    let rs = RUST.stage(pair, &rust)?;
    let py = PYTHON.stage(pair, &python)?;
    let limits = ResolutionLimits::default();
    let requests = [RUST.request(&root, &rust), PYTHON.request(&root, &python)];

    // Review both signatures and both archives before the first private install.
    let approve = |r: &signed::Request<'_>| signed::verify(r, limits, expired)?.approval_digest();
    let approvals = [approve(&requests[0])?, approve(&requests[1])?];
    let rs = RUST.module_bytes(&rs)?;
    let py = PYTHON.module_bytes(&py)?;
    for (request, approval) in requests.iter().zip(approvals) {
        signed::apply(request, &approval, limits, expired)?;
    }
    sessions(&root)?;
    work.close()?;
    if expired() {
        return Err("review expired".into());
    }
    let fixtures = output.join("fixtures");
    fs::create_dir(&fixtures)?;
    RUST.fixture(&fixtures, &rs)?;
    PYTHON.fixture(&fixtures, &py)?;
    println!(
        "Rust {} and Python {} passed signed installation, session and revocation checks",
        RUST.id, PYTHON.id
    );
    Ok(())
}

fn main() -> Result {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [flag, pair, output] if flag == "--reviewed-previews" => {
            run(Path::new(pair), Path::new(output))
        }
        _ => Err("use scripts/validate_released_languages.sh after operator review".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn both_releases_must_be_public_and_both_grants_current() {
        assert!(!valid_time(1_797_815_001));
        assert!(valid_time(1_797_815_002));
        assert!(valid_time(1_800_367_799));
        // Signed metadata lasts 19 seconds longer than the permission.
        assert!(!valid_time(1_800_367_800));
        assert!(!valid_time(1_800_367_818));
    }

    #[test]
    fn inventory_requires_the_exact_set_even_on_case_insensitive_volumes() -> Result {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().canonicalize()?;
        let names = ["rust", "python"];
        fs::create_dir(dir.join("rust"))?;
        assert!(inventory(&dir, &names).is_err());
        fs::create_dir(dir.join("python"))?;
        inventory(&dir, &names)?;
        assert!(inventory(&dir, &["Rust", "python"]).is_err());
        assert!(inventory(&dir, &["rust", "rust"]).is_err());
        fs::write(dir.join(".extra"), b"")?;
        assert!(inventory(&dir, &names).is_err());
        assert!(inventory(Path::new("."), &names).is_err());
        Ok(())
    }

    #[test]
    fn matching_length_is_insufficient_and_growth_is_bounded() -> Result {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("target");
        fs::write(&path, b"abc")?;
        assert_eq!(pinned(&path, 3, ABC)?, b"abc");
        assert!(pinned(&path, 4, ABC).is_err());
        assert!(pinned(&path, 2, ABC).is_err());
        fs::write(&path, b"abd")?;
        assert!(pinned(&path, 3, ABC).is_err());
        assert!(pinned(temp.path(), 3, ABC).is_err());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn reject_links_on_files_and_directory_ancestors_and_reject_devices() -> Result {
        use std::os::unix::fs::{FileTypeExt, symlink};
        let temp = tempfile::tempdir()?;
        let dir = temp.path().canonicalize()?;
        let child = dir.join("pair/rust");
        fs::create_dir_all(&child)?;
        symlink(dir.join("pair"), dir.join("link"))?;
        assert!(inventory(&dir.join("link/."), &["rust"]).is_err());
        assert!(inventory(&dir.join("link/rust"), &[]).is_err());
        assert!(inventory(&dir.join("pair/../pair/rust"), &[]).is_err());
        let file = child.join("file");
        fs::write(&file, b"abc")?;
        symlink(&file, child.join("symlink"))?;
        assert!(pinned(&child.join("symlink"), 3, ABC).is_err());
        fs::hard_link(&file, child.join("hardlink"))?;
        assert!(pinned(&file, 3, ABC).is_err());
        // A socket under a long TMPDIR can fail to bind before this check.
        let device = Path::new("/dev/null");
        assert!(fs::symlink_metadata(device)?.file_type().is_char_device());
        let err = pinned(device, 0, ABC).expect_err("rejected before open");
        assert_eq!(err.to_string(), "unexpected file type or length");
        Ok(())
    }
}
