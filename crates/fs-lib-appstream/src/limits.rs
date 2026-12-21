//! Pattern: Value Object – what a reader may accept, as data. The caller names the limits; the crate holds the defaults as named
//! values in this one place (nothing is hidden in the reader).

use crate::{Collection, Component, Metainfo, ReadError, reader};

/// Limits for reading text that does not come from us (a distribution catalog, a downloaded file).
///
/// [`ReadLimits::default`] sets no byte or node limit, so the existing reader [`crate::RoxmltreeMetainfo`] keeps its behaviour:
/// the caller limits what it hands in. [`ReadLimits::untrusted`] is the named profile for foreign data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ReadLimits {
    /// The most bytes of XML text accepted; `None` = no limit.
    pub max_bytes: Option<usize>,
    /// The most XML nodes accepted (elements, texts, comments); `None` = no limit.
    pub max_nodes: Option<u32>,
    /// How deep inside an unknown element the reader keeps children ([`crate::Foreign`]); deeper children are dropped and
    /// named in the component's `warnings`.
    pub max_foreign_depth: u32,
}

impl ReadLimits {
    /// Bytes accepted by the profile for foreign data: 256 MiB (the Flathub collection is about 100 MiB of text).
    pub const UNTRUSTED_MAX_BYTES: usize = 256 * 1024 * 1024;
    /// Nodes accepted by the profile for foreign data.
    pub const UNTRUSTED_MAX_NODES: u32 = 20_000_000;
    /// Default depth kept inside an unknown element.
    pub const DEFAULT_FOREIGN_DEPTH: u32 = 16;

    /// The profile for data from outside: byte and node limits set.
    #[must_use]
    pub const fn untrusted() -> Self {
        Self {
            max_bytes: Some(Self::UNTRUSTED_MAX_BYTES),
            max_nodes: Some(Self::UNTRUSTED_MAX_NODES),
            max_foreign_depth: Self::DEFAULT_FOREIGN_DEPTH,
        }
    }

    /// The same limits with another byte limit (`None` = none).
    #[must_use]
    pub const fn with_max_bytes(mut self, max: Option<usize>) -> Self {
        self.max_bytes = max;
        self
    }

    /// The same limits with another depth kept inside an unknown element.
    #[must_use]
    pub const fn with_max_foreign_depth(mut self, depth: u32) -> Self {
        self.max_foreign_depth = depth;
        self
    }

    /// The same limits with another node limit (`None` = none).
    #[must_use]
    pub const fn with_max_nodes(mut self, max: Option<u32>) -> Self {
        self.max_nodes = max;
        self
    }
}

impl Default for ReadLimits {
    fn default() -> Self {
        Self {
            max_bytes: None,
            max_nodes: None,
            max_foreign_depth: Self::DEFAULT_FOREIGN_DEPTH,
        }
    }
}

/// Pattern: Adapter – the `roxmltree` reader with [`ReadLimits`]: refuses text over the limits before or while parsing. A file with a
/// DOCTYPE is refused as with every reader of this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitedMetainfo {
    limits: ReadLimits,
}

impl LimitedMetainfo {
    /// A reader that keeps these limits.
    #[must_use]
    pub const fn new(limits: ReadLimits) -> Self {
        Self { limits }
    }

    /// The limits this reader keeps.
    #[must_use]
    pub const fn limits(&self) -> ReadLimits {
        self.limits
    }
}

impl Metainfo for LimitedMetainfo {
    fn read_collection(&self, xml: &str) -> Result<Collection, ReadError> {
        reader::read_collection(xml, &self.limits)
    }

    fn read_component(&self, xml: &str) -> Result<Component, ReadError> {
        reader::read_component(xml, &self.limits)
    }
}
