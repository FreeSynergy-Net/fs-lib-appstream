//! Pattern: Adapter – reads `AppStream` XML (a collection and a single metainfo file) into typed data; the port [`Metainfo`]
//! (a trait) lets the reader be swapped later without any consumer changing.
//!
//! Standard: freedesktop `AppStream` (collection metadata, `<custom>` for extensions). This crate is only the FORMAT
//! level; the mapping to package offers (kind, format, version, "fits this machine") stays with the package module.
//!
//! # What is read, and what is not
//! The reader returns exactly this, and nothing else: the root attributes of `<components>` (all kept; `fs-serial` and
//! `fs-expires` as numbers); per `<component>` the `type`, `<id>`, `<name>`, `<summary>`, `<description>` (markup kept),
//! `<project_license>`, `<url>`, `<icon>`, `<screenshots>`, `<releases>` with `<artifacts>`, `<provides><mediatype>`,
//! `<extends>`, `<requires>`/`<recommends>`/`<supports>` and every `<custom><value key>` (several per key). All attributes
//! of the root, `<icon>`, `<image>` and `<artifact>` are kept, including our `fs-*` ones.
//! NOT delivered, skipped without a trace: every other element (for example `developer_name`, `keywords`, `categories`,
//! `launchable`, `bundle`, `content_rating`, `metadata`, other children of `<provides>`) and the attributes of `<release>`
//! (besides `version`, `type`, and `date` or else `timestamp`), `<url>` (only `type` is delivered), `<checksum>` (only `type` is delivered), `<size>` (only `type` is delivered),
//! `<screenshot>` (besides `type="default"`) and of the entries of the relations (besides `version` and `compare`). The
//! result is therefore NOT a lossless copy of the file.
//! What cannot be read is reported, not hidden: a component without `<id>` is listed in `Collection::errors`; a release
//! without `version`, a number that is not a number and a `<value>` without `key` are named in `Component::warnings`.
//!
//! # What is not checked
//! Checksums (`<checksum>`, `fs-sha256`) and signatures (`fs-signature`) are only READ as text, never verified. There is
//! no size limit: the caller limits what it hands in. A file with a DOCTYPE is refused (`roxmltree` default; protects against
//! entity attacks).
//!
//! The reader `RoxmltreeMetainfo` (roxmltree) is the first adapter of the port.
#![deny(missing_docs)]

mod component;
mod error;
mod port;
mod reader;
mod reader_release;
mod relation;
mod release;
mod text;

pub use component::{Collection, Component, ComponentKind, Icon, Image, Screenshot, Url};
pub use error::{ComponentError, ReadError};
pub use port::Metainfo;
pub use reader::RoxmltreeMetainfo;
pub use relation::{Compare, Relation, RelationItem, RelationKind};
pub use release::{Artifact, Checksum, Release, Size};
pub use text::{Custom, Translated, flat_text};
