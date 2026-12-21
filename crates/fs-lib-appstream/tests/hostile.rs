//! IC-0b: hostile input is refused or bounded, never swallowed; the limits are data.

use fs_lib_appstream::{LimitedMetainfo, Metainfo, ReadLimits, RoxmltreeMetainfo};

#[test]
fn a_hostile_text_is_refused_not_swallowed() {
    // A DOCTYPE (entity attacks, external entities) is always refused.
    let bomb = r#"<?xml version="1.0"?><!DOCTYPE lolz [<!ENTITY lol "lol"><!ENTITY lol2 "&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;">]><components><component><id>&lol2;</id></component></components>"#;
    assert!(RoxmltreeMetainfo.read_collection(bomb).is_err());
    let external = r#"<?xml version="1.0"?><!DOCTYPE c [<!ENTITY x SYSTEM "file:///etc/passwd">]><components><component><id>&x;</id></component></components>"#;
    assert!(RoxmltreeMetainfo.read_collection(external).is_err());
    let strict = LimitedMetainfo::new(ReadLimits::untrusted());
    assert!(strict.read_collection(bomb).is_err());
    assert!(strict.read_collection(external).is_err());
}

#[test]
fn the_byte_and_node_limits_are_data_and_refuse_over_size_text() {
    let big = format!(
        "<components><component><id>a</id><summary>{}</summary></component></components>",
        "x".repeat(10_000)
    );
    let small = LimitedMetainfo::new(ReadLimits::untrusted().with_max_bytes(Some(1_000)));
    let err = small.read_collection(&big).unwrap_err();
    assert!(err.message.contains("limit"), "{err}");
    // The same text is read when the limit allows it, and by the reader without a limit.
    assert!(
        LimitedMetainfo::new(ReadLimits::untrusted())
            .read_collection(&big)
            .is_ok()
    );
    assert!(RoxmltreeMetainfo.read_collection(&big).is_ok());
    // Too many nodes stop the parser.
    let many = format!(
        "<components>{}</components>",
        "<component><id>a</id></component>".repeat(1_000)
    );
    let few = LimitedMetainfo::new(ReadLimits::untrusted().with_max_nodes(Some(100)));
    assert!(few.read_collection(&many).is_err());
}

#[test]
fn very_deep_nesting_does_not_crash_the_reader() {
    let deep = format!(
        "<components><component><id>a</id><x>{}{}</x></component></components>",
        "<d>".repeat(5_000),
        "</d>".repeat(5_000)
    );
    // roxmltree stops the nesting itself; the answer is an error or a bounded foreign part, never a stack overflow.
    let result = LimitedMetainfo::new(ReadLimits::untrusted()).read_collection(&deep);
    if let Ok(c) = result {
        assert_eq!(c.components.len(), 1);
    }
}
