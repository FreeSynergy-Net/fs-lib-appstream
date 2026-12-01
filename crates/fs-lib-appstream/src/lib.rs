//! Pattern: Adapter – reads `AppStream` XML (a collection and a single metainfo file) into a typed, lossless view; the
//! port [`Metainfo`] (a trait) lets the reader be swapped later without any consumer changing.
//!
//! Standard: freedesktop `AppStream` (collection metadata, `<custom>` for extensions). This crate is only the FORMAT
//! level: what the file says, with every attribute (also our `fs-*` ones), unknown values kept as text and one error per
//! broken component instead of one error for the whole file. The mapping to package offers (kind, format, version,
//! "fits this machine") stays with the package module. The reader `RoxmltreeMetainfo` (roxmltree) is the first adapter of the port.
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
