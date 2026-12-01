//! Pattern: Value Object – releases and their artifacts (file, platform, checksums, sizes, our `fs-*` attributes).

use crate::Translated;

/// `<release>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Release {
    /// `version`.
    pub version: String,
    /// `type` (`stable`, `development`, ...) as written; `None` when absent.
    pub kind: Option<String>,
    /// `date` or `timestamp` exactly as written (not parsed here: ISO with time is allowed by the specification).
    pub date: Option<String>,
    /// `<description>`, markup kept.
    pub description: Translated,
    /// `<artifacts>` of this release.
    pub artifacts: Vec<Artifact>,
}

impl Release {
    /// A release of this version and nothing else.
    #[must_use]
    pub fn new(version: impl Into<String>) -> Self {
        Self {
            version: version.into(),
            kind: None,
            date: None,
            description: Translated::new(),
            artifacts: Vec::new(),
        }
    }
}

/// `<artifact type="binary" platform="x86_64-linux-gnu" fs-format="rpm" fs-signature="...">`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Artifact {
    /// `type` (`binary`, `source`) as written.
    pub kind: Option<String>,
    /// `platform`.
    pub platform: Option<String>,
    /// `<location>` addresses.
    pub locations: Vec<String>,
    /// `<checksum>` entries (a type is kept as written, also an unknown one).
    pub checksums: Vec<Checksum>,
    /// `<size>` entries.
    pub sizes: Vec<Size>,
    /// `fs-format`: the delivery format (`rpm`, `deb`, `exe`, ...).
    pub fs_format: Option<String>,
    /// `fs-signature`: address of the detached signature.
    pub fs_signature: Option<String>,
    /// Attributes not named above, as written.
    pub other_attributes: Vec<(String, String)>,
}

impl Artifact {
    /// An artifact without any attribute.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: None,
            platform: None,
            locations: Vec::new(),
            checksums: Vec::new(),
            sizes: Vec::new(),
            fs_format: None,
            fs_signature: None,
            other_attributes: Vec::new(),
        }
    }
}

impl Default for Artifact {
    fn default() -> Self {
        Self::new()
    }
}

/// `<checksum type="sha256">...</checksum>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Checksum {
    /// The `type` as written (`sha256`, `sha512`, ...).
    pub kind: String,
    /// The hex text.
    pub value: String,
}

impl Checksum {
    /// A checksum of this type.
    #[must_use]
    pub fn new(kind: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            value: value.into(),
        }
    }
}

/// `<size type="download">12345</size>` (`download` or `installed`), in bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Size {
    /// The `type` as written.
    pub kind: String,
    /// Bytes.
    pub bytes: u64,
}

impl Size {
    /// A size of this type.
    #[must_use]
    pub fn new(kind: impl Into<String>, bytes: u64) -> Self {
        Self {
            kind: kind.into(),
            bytes,
        }
    }
}
