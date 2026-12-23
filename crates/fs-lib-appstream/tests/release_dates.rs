//! `date` and `timestamp` of a release are kept apart, each exactly as written.

use fs_lib_appstream::{Metainfo, Release, RoxmltreeMetainfo};

fn releases(xml_releases: &str) -> Vec<Release> {
    let xml = format!(
        "<components><component><id>a</id><releases>{xml_releases}</releases></component></components>"
    );
    let mut c = RoxmltreeMetainfo.read_collection(&xml).unwrap();
    c.components.remove(0).releases
}

fn pair(r: &Release) -> (Option<&str>, Option<&str>) {
    (r.date.as_deref(), r.timestamp.as_deref())
}

#[test]
fn a_new_release_has_neither() {
    assert_eq!(pair(&Release::new(None)), (None, None));
}

#[test]
fn date_only_leaves_the_timestamp_empty() {
    let r = releases(r#"<release version="1" date="2020-01-01T10:00:00Z"/>"#);
    assert_eq!(pair(&r[0]), (Some("2020-01-01T10:00:00Z"), None));
}

#[test]
fn timestamp_only_leaves_the_date_empty() {
    let r = releases(r#"<release version="1" timestamp="1071878400"/>"#);
    assert_eq!(pair(&r[0]), (None, Some("1071878400")));
}

#[test]
fn both_are_kept_apart_as_written() {
    let r = releases(r#"<release version="1" date="2020-01-01" timestamp="1577836800"/>"#);
    assert_eq!(pair(&r[0]), (Some("2020-01-01"), Some("1577836800")));
}

#[test]
fn neither_leaves_both_empty_and_other_attributes_stay_out_of_the_pair() {
    let r = releases(r#"<release version="1" urgency="high"/>"#);
    assert_eq!(pair(&r[0]), (None, None));
    assert_eq!(r[0].other_attributes, [("urgency".into(), "high".into())]);
}

#[test]
fn neither_name_lands_in_other_attributes() {
    let r = releases(r#"<release date="d" timestamp="t"/>"#);
    assert_eq!(r[0].other_attributes, []);
}

#[test]
fn the_fedora_excerpt_keeps_its_timestamps_and_has_no_date() {
    let xml = include_str!("data/fedora-3.xml");
    let c = RoxmltreeMetainfo.read_collection(xml).unwrap();
    let all: Vec<_> = c.components.iter().flat_map(|x| &x.releases).collect();
    assert_eq!(
        all.iter().filter(|r| r.timestamp.is_some()).count(),
        xml.matches(" timestamp=\"").count()
    );
    assert!(all.iter().all(|r| r.date.is_none()));
    assert!(
        all.iter()
            .any(|r| r.timestamp.as_deref() == Some("1071878400"))
    );
}
