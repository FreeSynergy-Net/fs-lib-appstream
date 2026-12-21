//! IC-0b: small shapes of the reader: content rating levels, the older developer name, an unknown element kept whole.

use fs_lib_appstream::{
    Collection, ContentLevel, LimitedMetainfo, Metainfo, ReadLimits, RoxmltreeMetainfo,
};

fn read(xml: &str) -> Collection {
    RoxmltreeMetainfo.read_collection(xml).unwrap()
}

#[test]
fn content_rating_levels_are_words_not_text() {
    let c = read(
        r#"<components><component><id>a</id><content_rating type="oars-1.1">
<content_attribute id="violence-cartoon">mild</content_attribute><content_attribute id="x">weird</content_attribute>
</content_rating></component></components>"#,
    );
    let r = &c.components[0].content_ratings[0];
    assert_eq!(r.scheme, "oars-1.1");
    assert_eq!(
        r.attributes[0],
        ("violence-cartoon".to_owned(), ContentLevel::Mild)
    );
    assert_eq!(r.attributes[1].1, ContentLevel::Other("weird".to_owned()));
}

#[test]
fn legacy_developer_name_is_read_as_a_developer_without_id() {
    let c = read(
        "<components><component><id>a</id><developer_name>The Team</developer_name></component></components>",
    );
    let d = c.components[0].developer.as_ref().unwrap();
    assert_eq!(
        (d.id.as_deref(), d.name.exact(None)),
        (None, Some("The Team"))
    );
}

#[test]
fn an_unknown_element_is_kept_whole_and_too_deep_children_are_named() {
    let xml = r#"<components><component><id>a</id>
<x-thing k="v" xml:lang="de">text<inner><deeper><deepest/></deeper></inner></x-thing></component></components>"#;
    let c = LimitedMetainfo::new(ReadLimits::default().with_max_foreign_depth(1))
        .read_collection(xml)
        .unwrap();
    let f = &c.components[0].foreign[0];
    assert_eq!(f.name, "x-thing");
    assert_eq!(f.text, "text");
    assert!(f.attributes.contains(&("k".to_owned(), "v".to_owned())));
    assert!(
        f.attributes
            .contains(&("xml:lang".to_owned(), "de".to_owned()))
    );
    assert_eq!(f.children[0].name, "inner");
    assert_eq!(f.children[0].children, []);
    assert!(
        c.components[0]
            .warnings
            .iter()
            .any(|w| w.contains("depth limit"))
    );
}
