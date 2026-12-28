//! The direct release pins are independent of the signed catalog.
//! The 0.1.0 entries come from talos-plugins at 7535cd755,
//! docs/releases/languages-0.1.0.json (ADR-163 and ADR-165).

use super::{Language, Result};

/// Exact direct release targets. Installing one does not create a
/// signed selection or grant publisher trust.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DirectLanguage {
    /// The Rust preview.
    Rust,
    /// The Python preview.
    Python,
    /// The Go release.
    Go,
    /// The C release.
    C,
    /// The C++ release.
    Cpp,
    /// The Java release.
    Java,
    /// The Kotlin release.
    Kotlin,
    /// The C# release.
    CSharp,
    /// The Dart release.
    Dart,
    /// The Swift release.
    Swift,
}

impl From<Language> for DirectLanguage {
    fn from(value: Language) -> Self {
        match value {
            Language::Rust => Self::Rust,
            Language::Python => Self::Python,
        }
    }
}

struct Release {
    name: &'static str,
    id: &'static str,
    version: &'static str,
    asset: (&'static str, usize),
    module: Option<(&'static str, usize)>,
}

// Keep each spelling, version and pair of pins together. Construct the
// static ID and asset name from those literals, never from user input.
macro_rules! package {
    ($name:literal, $version:literal, $sha:literal, $size:literal, $module:expr $(,)?) => {
        Release {
            name: $name,
            id: concat!("talos-language-", $name),
            version: $version,
            asset: (
                concat!(
                    $sha,
                    ".talos-language-",
                    $name,
                    "-",
                    $version,
                    "-portable.tbnd"
                ),
                $size,
            ),
            module: $module,
        }
    };
}

impl DirectLanguage {
    /// Direct targets in local inventory order.
    pub const ALL: &'static [Self] = &[
        Self::Rust,
        Self::Python,
        Self::Go,
        Self::C,
        Self::Cpp,
        Self::Java,
        Self::Kotlin,
        Self::CSharp,
        Self::Dart,
        Self::Swift,
    ];

    const fn release(self) -> Release {
        match self {
            Self::Rust => package!(
                "rust",
                "0.3.0",
                "c1c3d33fd89709ded2a67e18caf2bff66b175f92565afb18e58c6dac91e28210",
                535_922,
                None,
            ),
            Self::Python => package!(
                "python",
                "0.3.0",
                "fb58f4a4f41b1cdb7b45379abe00cfcd1ad79979577e21f7a0a074a67d9ef645",
                430_942,
                None,
            ),
            Self::Go => package!(
                "go",
                "0.1.0",
                "da56be8159a8bdb2d9bc273544754336ab37d5d48685703b75f3e3f08c78b4f2",
                390_781,
                Some((
                    "sha256:55cbead158c7034fbcbb0cfec853ca59668119f901b6146c6d7ebd9f1c96ac6d",
                    1_396_676,
                )),
            ),
            Self::C => package!(
                "c",
                "0.1.0",
                "e1e1c59f4dd7bd5a0ef0f7b25e9d55dc803a4c31e2302f9d8736981831110402",
                413_979,
                Some((
                    "sha256:7d4630d7152b43bad8dbad581c6c548891baac1f2c32eb2a99dfb4f9bd91dafe",
                    1_819_589,
                )),
            ),
            Self::Cpp => package!(
                "cpp",
                "0.1.0",
                "6c8040547a78d56f4e96df93d54014e1ac1fe689c75d2506e00ee9e07dacbcc0",
                649_564,
                Some((
                    "sha256:4691d04c4140c59e22c53f4fa996f216567807c73d677a896bc1fd1e22360ddb",
                    6_630_067,
                )),
            ),
            Self::Java => package!(
                "java",
                "0.1.0",
                "e2329705fbd6ed7d80be900c969a9bca67d3524fbb2b515fea68f4777afbbb3f",
                401_554,
                Some((
                    "sha256:658ba156d01d5f7bfb3b11b82f8160b5a764a9bb700f974af4d19f150b5fd87b",
                    1_597_336,
                )),
            ),
            Self::Kotlin => package!(
                "kotlin",
                "0.1.0",
                "f1b481ee40e3b9f10a786ca49f3b8ce75a05ea28d4aef32fd6b596400f49d8fe",
                611_286,
                Some((
                    "sha256:5d7546acc96bcb088a014818fc08b1a7bb3a56288a721b0684efa09b6500d9d8",
                    6_676_451,
                )),
            ),
            Self::CSharp => package!(
                "c-sharp",
                "0.1.0",
                "147b9683d0977e32561c0ecb5a02b37e91042e86ecc79894999e3f5eb68ea27d",
                571_686,
                Some((
                    "sha256:9a5211731bca48827c4fb8bc5c931b2934247a3503efdca20e27c09539915b08",
                    6_297_814,
                )),
            ),
            Self::Dart => package!(
                "dart",
                "0.1.0",
                "043cb407e23f9515052dcf56c3d4e028904b7feb0bddb6dce2e3b9d248a4bce8",
                446_531,
                Some((
                    "sha256:dec39e463d75bb739d4e21dc889f4555e9e291015a623e39f79f779a556dbef9",
                    2_163_188,
                )),
            ),
            Self::Swift => package!(
                "swift",
                "0.1.0",
                "dd600923e4b4bc25dc7b9a7f85ce04a95340d119ed042d376552c7e44c328f2e",
                588_516,
                Some((
                    "sha256:ce7903b1cd80c096a1e650d4b562acf4c7c37f75dd7a0b92620be215a73a9827",
                    4_579_330,
                )),
            ),
        }
    }

    /// Match a canonical download name without accepting aliases.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|lang| lang.name() == name)
    }

    /// Canonical language name for the single guest.
    pub fn name(self) -> &'static str {
        self.release().name
    }

    /// Exact GitHub Release file name and byte count. A digest prefix is part
    /// of the name. Callers still need to verify the actual bytes.
    pub fn asset(self) -> (&'static str, usize) {
        self.release().asset
    }

    /// Expected `sha256:` digest and byte count of the unpacked WASM guest.
    /// The legacy Rust and Python previews have no separate module pin.
    pub fn module_pin(self) -> Option<(&'static str, usize)> {
        self.release().module
    }

    /// Version offered by the direct installer. Never resolve a moving tag.
    pub const fn version(self) -> &'static str {
        self.release().version
    }

    /// Stable Bundle ID and expected sole component ID.
    pub fn id(self) -> &'static str {
        self.release().id
    }

    /// Stable GitHub Releases asset base for an exact numeric tag (ADR-138).
    /// This identifies a location only. Authenticate the publisher separately.
    pub fn github_base(self, version: &str) -> Result<String> {
        super::super::target::version(version)?;
        Ok(format!(
            "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-{}-v{version}/",
            self.id()
        ))
    }
}
