//! Test-only reference: our reader against `appstreamcli convert` (libappstream). Nothing of it is linked or needed to build.
//! Compared per component: id, name (default language), and the release versions (as sorted lists: the tool sorts releases newest first, we keep the document order, found by this test on fedora-3.xml); plus the component count.
//! Without `appstreamcli` on the machine every test prints one line and returns.

use std::path::PathBuf;
use std::process::Command;

use fs_lib_appstream::{Metainfo, RoxmltreeMetainfo};

/// One component as a fact row: id, name, release versions.
type Facts = Vec<(String, Option<String>, Vec<String>)>;

const SAMPLES: [&str; 3] = [
    include_str!("data/catalog-excerpt.xml"),
    include_str!("data/fedora-3.xml"),
    include_str!("data/flathub-3.xml"),
];

const TIMESTAMP_ONLY: &str = r#"<components version="1.0" origin="x">
<component type="desktop-application"><id>a.desktop</id><name>A</name><summary>s</summary>
<releases><release version="1.0" timestamp="1577836800"/><release version="0.9" date="2019-01-01"/></releases></component>
</components>"#;

const MARKUP: &str = r#"<components version="1.0" origin="x">
<component type="desktop-application"><id>m.desktop</id><name>M</name><summary>s</summary>
<description><p>Hi <em>there</em> &amp; <code>x</code></p><ul><li>one</li><li>two</li></ul></description>
<releases><release version="2.0"><description><p>New <em>things</em></p></description></release></releases></component>
<component type="service"><id>s</id><name>S</name></component>
</components>"#;

const NO_ID: &str = r#"<components version="1.0" origin="x">
<component><name>no id</name></component>
<component type="service"><id>b</id><name>B</name></component>
</components>"#;

/// The same collection without the component that has no id.
const NO_ID_REMOVED: &str = r#"<components version="1.0" origin="x">
<component type="service"><id>b</id><name>B</name></component>
</components>"#;

fn work_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("appstreamcli");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// What running the tool gave.
enum Tool {
    Missing,
    Refused,
    Facts(Facts),
}

fn tool_facts(label: &str, xml: &str) -> Tool {
    let dir = work_dir();
    let (input, output) = (
        dir.join(format!("{label}.xml")),
        dir.join(format!("{label}.yml")),
    );
    std::fs::write(&input, xml).unwrap();
    let _ = std::fs::remove_file(&output);
    let run = Command::new("appstreamcli")
        .env("LC_ALL", "C")
        .args(["convert", "--format=yaml"])
        .arg(&input)
        .arg(&output)
        .output();
    let Ok(run) = run else {
        eprintln!("appstreamcli not installed: comparison skipped");
        return Tool::Missing;
    };
    if !run.status.success() {
        return Tool::Refused;
    }
    Tool::Facts(parse_yaml(&std::fs::read_to_string(output).unwrap()))
}

/// Reads only what the comparison needs from the tool's DEP-11 output (top-level `ID`, `Name` default, `Releases` versions).
fn parse_yaml(yaml: &str) -> Facts {
    // The tool quotes scalars in some versions (`'0.9'`, `"a.desktop"`) and not in others: take both quote styles away.
    let unquote = |t: &str| t.trim().trim_matches(['"', '\'']).to_owned();
    let (mut out, mut section): (Facts, &str) = (Vec::new(), "");
    for line in yaml.lines() {
        if let Some(id) = line.strip_prefix("ID: ") {
            out.push((unquote(id), None, Vec::new()));
        } else if !line.starts_with([' ', '-']) && line.ends_with(':') {
            section = line.trim_end_matches(':');
        } else if let (Some(last), true) = (out.last_mut(), section == "Name") {
            if let Some(n) = line.strip_prefix("  C: ") {
                last.1 = Some(unquote(n));
            }
        } else if let (Some(last), Some(v), "Releases") =
            (out.last_mut(), line.strip_prefix("- version: "), section)
        {
            last.2.push(unquote(v));
        }
    }
    out
}

fn our_facts(xml: &str) -> Facts {
    let c = RoxmltreeMetainfo.read_collection(xml).unwrap();
    c.components
        .iter()
        .map(|x| {
            let versions = x
                .releases
                .iter()
                .filter_map(|r| r.version.clone())
                .collect();
            (
                x.id.clone(),
                x.name.exact(None).map(str::to_owned),
                versions,
            )
        })
        .collect()
}

fn assert_same(label: &str, xml: &str) {
    let tool = match tool_facts(label, xml) {
        Tool::Missing => return,
        Tool::Refused => panic!("appstreamcli refused {label}"),
        Tool::Facts(f) => f,
    };
    let (mut ours, mut tool) = (our_facts(xml), tool);
    assert_eq!(ours.len(), tool.len(), "{label}: component count");
    for row in ours.iter_mut().chain(tool.iter_mut()) {
        row.2.sort();
    }
    assert_eq!(ours, tool, "{label}: id, name, release versions");
    assert_ne!(ours.len(), 0, "{label}: nothing compared");
}

#[test]
fn the_real_samples_agree_with_the_tool() {
    for (n, xml) in SAMPLES.iter().enumerate() {
        assert_same(&format!("sample-{n}"), xml);
    }
}

#[test]
fn a_release_with_only_a_timestamp_agrees() {
    assert_same("timestamp-only", TIMESTAMP_ONLY);
}

#[test]
fn a_description_with_markup_agrees() {
    assert_same("markup", MARKUP);
}

#[test]
fn a_component_without_id_is_refused_by_both_and_the_rest_agrees() {
    // The tool refuses the whole file; we skip that component, name it and keep the other.
    match tool_facts("no-id", NO_ID) {
        Tool::Missing => return,
        Tool::Refused => {}
        Tool::Facts(_) => panic!("appstreamcli accepted a component without id"),
    }
    let c = RoxmltreeMetainfo.read_collection(NO_ID).unwrap();
    assert_eq!((c.components.len(), c.errors.len()), (1, 1));
    assert_eq!(our_facts(NO_ID), our_facts(NO_ID_REMOVED));
    assert_same("no-id-removed", NO_ID_REMOVED);
}

/// The same facts read from the tool's output whether it quotes scalars (newer tool versions) or not.
#[test]
fn the_yaml_reader_takes_quoted_and_plain_scalars() {
    let plain = "---\nID: a.desktop\nName:\n  C: A\nReleases:\n- version: 1.0\n- version: 0.9\n";
    let quoted = "---\nID: \"a.desktop\"\nName:\n  C: 'A'\nReleases:\n- version: '1.0'\n- version: \"0.9\"\n";
    let expected = vec![(
        "a.desktop".to_owned(),
        Some("A".to_owned()),
        vec!["1.0".to_owned(), "0.9".to_owned()],
    )];
    assert_eq!(parse_yaml(plain), expected);
    assert_eq!(parse_yaml(quoted), expected);
}
