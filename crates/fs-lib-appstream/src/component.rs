//! Pattern: Value Object – the format view of a collection and its components; plain data, no reading logic.
//!
//! Every struct that can grow is `#[non_exhaustive]` with a constructor, so a new field is not a breaking change.
//! Attributes this crate does not name are kept in `other_attributes`, so nothing a file says is lost.

use crate::{Custom, Relation, Translated, error::ComponentError};

/// A collection (`<components>`): the root attributes, the components that could be read and the ones that could not.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Collection {
    /// `version` of the root.
    pub version: Option<String>,
    /// `origin` of the root.
    pub origin: Option<String>,
    /// `fs-serial`: counts up with every published catalog; an older one than seen before is a rollback.
    pub fs_serial: Option<u64>,
    /// `fs-expires`: Unix seconds after which the catalog is stale.
    pub fs_expires: Option<u64>,
    /// Root attributes not named above, as written.
    pub other_attributes: Vec<(String, String)>,
    /// The components that could be read, in file order.
    pub components: Vec<Component>,
    /// The components that could not be read, with the reason (never dropped silently).
    pub errors: Vec<ComponentError>,
}

impl Collection {
    /// An empty collection.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The `type` of a component. An unknown value is kept (`Other`), it is not an error: the caller decides what to do with it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ComponentKind {
    /// `generic`.
    Generic,
    /// `desktop-application`.
    DesktopApplication,
    /// `console-application`.
    ConsoleApplication,
    /// `web-application`.
    WebApplication,
    /// `addon`.
    Addon,
    /// `service`.
    Service,
    /// `runtime`.
    Runtime,
    /// Any other value, as written.
    Other(String),
}

/// A component (`<component>`): one program, module, addon or service.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Component {
    /// `<id>`.
    pub id: String,
    /// The `type` attribute; `Generic` when absent (the `AppStream` default).
    pub kind: ComponentKind,
    /// `<name>`.
    pub name: Translated,
    /// `<summary>`.
    pub summary: Translated,
    /// `<description>`, markup kept.
    pub description: Translated,
    /// `<project_license>`.
    pub project_license: Option<String>,
    /// `<url type="...">` entries.
    pub urls: Vec<Url>,
    /// `<icon>` entries.
    pub icons: Vec<Icon>,
    /// `<screenshots>` entries.
    pub screenshots: Vec<Screenshot>,
    /// `<releases>` entries, in file order.
    pub releases: Vec<Release>,
    /// `<provides><mediatype>` values.
    pub media_types: Vec<String>,
    /// `<extends>` ids.
    pub extends: Vec<String>,
    /// `requires`, `recommends` and `supports` blocks.
    pub relations: Vec<Relation>,
    /// `<custom>` values (also our `fs:` ones), several per key allowed.
    pub custom: Custom,
}

impl Component {
    /// A component with this id and kind and nothing else.
    #[must_use]
    pub fn new(id: impl Into<String>, kind: ComponentKind) -> Self {
        Self {
            id: id.into(),
            kind,
            name: Translated::new(),
            summary: Translated::new(),
            description: Translated::new(),
            project_license: None,
            urls: Vec::new(),
            icons: Vec::new(),
            screenshots: Vec::new(),
            releases: Vec::new(),
            media_types: Vec::new(),
            extends: Vec::new(),
            relations: Vec::new(),
            custom: Custom::new(),
        }
    }
}

/// `<url type="homepage">https://...</url>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Url {
    /// The `type` attribute as written (`homepage`, `bugtracker`, ...).
    pub kind: String,
    /// The address as written.
    pub value: String,
}

impl Url {
    /// An address of this type.
    #[must_use]
    pub fn new(kind: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            value: value.into(),
        }
    }
}

/// `<icon type="remote" fs-sha256="...">URL</icon>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Icon {
    /// `type` (`remote`, `stock`, `cached`, ...) as written.
    pub kind: String,
    /// The text of the element (address or name).
    pub value: String,
    /// `width`.
    pub width: Option<u32>,
    /// `height`.
    pub height: Option<u32>,
    /// `fs-sha256`: the hash of the file; an icon without one is never used by our consumers.
    pub fs_sha256: Option<String>,
    /// Attributes not named above, as written.
    pub other_attributes: Vec<(String, String)>,
}

impl Icon {
    /// An icon of this type with this text and no further attributes.
    #[must_use]
    pub fn new(kind: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            value: value.into(),
            width: None,
            height: None,
            fs_sha256: None,
            other_attributes: Vec::new(),
        }
    }
}

/// `<screenshot>`: its images and caption.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Screenshot {
    /// `type="default"` is the main one.
    pub default: bool,
    /// `<image>` entries.
    pub images: Vec<Image>,
    /// `<caption>`.
    pub caption: Translated,
}

impl Screenshot {
    /// A screenshot without images and caption.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// `<image type="source" fs-license="..." fs-source="...">URL</image>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Image {
    /// `type` (`source`, `thumbnail`) as written; `None` when absent.
    pub kind: Option<String>,
    /// The address.
    pub value: String,
    /// `width`.
    pub width: Option<u32>,
    /// `height`.
    pub height: Option<u32>,
    /// `fs-license`: the licence of the picture.
    pub fs_license: Option<String>,
    /// `fs-source`: where the picture comes from.
    pub fs_source: Option<String>,
    /// Attributes not named above, as written.
    pub other_attributes: Vec<(String, String)>,
}

impl Image {
    /// An image at this address and nothing else.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            kind: None,
            value: value.into(),
            width: None,
            height: None,
            fs_license: None,
            fs_source: None,
            other_attributes: Vec::new(),
        }
    }
}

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
