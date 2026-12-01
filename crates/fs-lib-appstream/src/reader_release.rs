//! Pattern: Adapter – the parts of a component that carry files and pictures (releases, artifacts, icons, screenshots).

use roxmltree::Node;

use crate::reader::{kids, number, others, translated};
use crate::{Artifact, Checksum, Icon, Image, Release, Screenshot, Size};

pub(crate) fn releases(c: Node) -> Result<Vec<Release>, String> {
    kids(c, "releases")
        .flat_map(|rs| kids(rs, "release"))
        .map(|r| {
            let version = r.attribute("version").ok_or("a <release> has no version")?;
            let mut out = Release::new(version);
            out.kind = r.attribute("type").map(str::to_owned);
            out.date = r
                .attribute("date")
                .or_else(|| r.attribute("timestamp"))
                .map(str::to_owned);
            out.description = translated(r, "description", true);
            out.artifacts = kids(r, "artifacts")
                .flat_map(|a| kids(a, "artifact"))
                .map(artifact)
                .collect::<Result<_, _>>()?;
            Ok(out)
        })
        .collect()
}

fn artifact(a: Node) -> Result<Artifact, String> {
    let mut out = Artifact::new();
    out.kind = a.attribute("type").map(str::to_owned);
    out.platform = a.attribute("platform").map(str::to_owned);
    out.fs_format = a.attribute("fs-format").map(str::to_owned);
    out.fs_signature = a.attribute("fs-signature").map(str::to_owned);
    out.other_attributes = others(a, &["type", "platform", "fs-format", "fs-signature"]);
    out.locations = kids(a, "location")
        .filter_map(|n| n.text())
        .map(|t| t.trim().to_owned())
        .collect();
    out.checksums = kids(a, "checksum")
        .map(|n| {
            Checksum::new(
                n.attribute("type").unwrap_or_default(),
                n.text().unwrap_or_default().trim(),
            )
        })
        .collect();
    for n in kids(a, "size") {
        let text = n.text().unwrap_or_default().trim();
        let bytes = text
            .parse()
            .map_err(|_| format!("<size> is not a number: `{text}`"))?;
        out.sizes
            .push(Size::new(n.attribute("type").unwrap_or_default(), bytes));
    }
    Ok(out)
}

pub(crate) fn icons(c: Node) -> Result<Vec<Icon>, String> {
    kids(c, "icon")
        .map(|n| {
            let mut i = Icon::new(
                n.attribute("type").unwrap_or_default(),
                n.text().unwrap_or_default().trim(),
            );
            i.width = number(n, "width")?;
            i.height = number(n, "height")?;
            i.fs_sha256 = n.attribute("fs-sha256").map(str::to_owned);
            i.other_attributes = others(n, &["type", "width", "height", "fs-sha256"]);
            Ok(i)
        })
        .collect()
}

pub(crate) fn screenshots(c: Node) -> Result<Vec<Screenshot>, String> {
    kids(c, "screenshots")
        .flat_map(|ss| kids(ss, "screenshot"))
        .map(|s| {
            let mut out = Screenshot::new();
            out.default = s.attribute("type") == Some("default");
            out.caption = translated(s, "caption", false);
            for n in kids(s, "image") {
                let mut i = Image::new(n.text().unwrap_or_default().trim());
                i.kind = n.attribute("type").map(str::to_owned);
                i.width = number(n, "width")?;
                i.height = number(n, "height")?;
                i.fs_sha256 = n.attribute("fs-sha256").map(str::to_owned);
                i.fs_license = n.attribute("fs-license").map(str::to_owned);
                i.fs_source = n.attribute("fs-source").map(str::to_owned);
                i.other_attributes = others(
                    n,
                    &[
                        "type",
                        "width",
                        "height",
                        "fs-sha256",
                        "fs-license",
                        "fs-source",
                    ],
                );
                out.images.push(i);
            }
            Ok(out)
        })
        .collect()
}
