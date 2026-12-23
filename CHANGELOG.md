# Changelog

Version = tag (number scheme 0.N.x: appending = x, a break = N). No tag is set by the work branch.

## Unreleased

### English

- Changed (BREAKING behaviour, rides the next breaking release 0.2.0; AI-written, Claude Sonnet 5.5, c6): `Release::date` now holds ONLY the `date` attribute as written; the `timestamp` attribute (AppStream: Unix seconds) moved to the new field `Release::timestamp`, also as written. Before, a release that had only a `timestamp` showed it in `date`; now `date` is `None` for it. Nothing is parsed and nothing falls back from one to the other. Migration: a reader of `Release::date` also reads `Release::timestamp`. Review point of 0.1.0 "keep date and timestamp separate".

## 0.1.1

### English

- Added (additive, nothing removed): the reader now delivers what AppStream carries beyond the first subset: `Component::developer` (also from the older `<developer_name>`), `metadata_license`, `categories`, `keywords` (with language), `launchables`, `bundles`, `provides` of every kind (`media_types` stays), `content_ratings` (levels as words), `languages`, `pkgnames`, `source_pkgname`, `description_blocks` (paragraphs and lists per language), `metadata`; `Icon::scale`; `Screenshot` and `Release` keep their other attributes and other children. Every element without a name here is kept whole in `Component::foreign` (name, attributes, text, children), so nothing is dropped silently.
- Added: `ReadLimits` (byte limit, node limit, depth kept inside an unknown element) and the reader `LimitedMetainfo`; `ReadLimits::untrusted()` is the named profile for foreign catalogs. `RoxmltreeMetainfo` keeps its behaviour (no limit). A DOCTYPE is refused as before.
- Tests: two real catalog excerpts (3 components of Flathub, 3 of a Fedora installation) with a check that no element name is lost and that the counts of typed values equal the counts in the text; hostile text (entity bomb, external entity, over-size, too many nodes, deep nesting).
- Doc: the crate docs state what is read and what is not.

## 0.1.0

### English

- First version: port `Metainfo` (`read_collection`, `read_component`) and the types of the format view (`Collection`, `Component`, `ComponentKind` with `Other`, `Translated`, `Custom` multi-map, `Release`, `Artifact`, `Icon`, `Screenshot`, `Image`, `Relation`/`RelationItem`/`Compare`, `ComponentError`, `ReadError`). Growing types are `#[non_exhaustive]` with constructors. `RoxmltreeMetainfo` reads a collection (root attributes `fs-serial`/`fs-expires`, partial loading with one error per broken component, open kinds such as `service`) and a single metainfo; `flat_text` for markup. Root, text and `<custom>` reading moved from `fs-packages-catalog` 561ebfb4888303bbb68583df8cff9ae7830eb35d (format level only), releases, artifacts, icons, screenshots and relations written new against it; roxmltree 0.21; tests from its pure XML cases plus an excerpt of the real catalog (e64ce1b).
- A component fails only when it has no `<id>`. A release without `version` (`Release::version` is an `Option`, a change against the P1 interface that was never released, as are `Size::bytes` as `Option<u64>` with `Size::text` and `Size::from_text` instead of `Size::new`), a `<size>`, `width` or `height` that is not a number (kept as text: `Size::text`, `other_attributes`) and a `<value>` without `key` (skipped) do not hide the component or its other releases; they are named in `Component::warnings`. Same as `fs-packages-catalog` 561ebfb (`entry.rs`: a bad old release does not hide the others).
- Honest scope: not a lossless copy. Only the elements and attributes named in the crate docs are delivered (other elements such as `developer_name`, `keywords`, `bundle` and the attributes of `<release>`, `<url>`, `<checksum>`, `<size>`, `<screenshot>` and relation items are not). Checksums and signatures are only read, never verified; no size limit; a file with a DOCTYPE is refused.
- `publish = ["freesynergy"]`; no `Cargo.lock` committed (library); CI pins are fs-release ec349bdb.
- Written with the help of Claude (Anthropic).

### Deutsch

- Erste Fassung: Port `Metainfo` und der Leser `RoxmltreeMetainfo` (aus `fs-packages-catalog` 561ebfb: Wurzel, Texte und `<custom>`; Releases, Artefakte, Icons, Screenshots und Relationen neu dagegen geschrieben; nur Format-Ebene). Typen wachsen mit `#[non_exhaustive]` und Konstruktoren.
- Ehrlich: keine verlustfreie Kopie. Nur die in der Crate-Doku genannten Elemente und Attribute werden geliefert, alles andere (z. B. `developer_name`, `keywords`, `bundle`) nicht. Prüfsummen und Signaturen werden nur gelesen, nie geprüft; keine Größengrenze; Dateien mit DOCTYPE werden abgewiesen.
- Nur ein fehlendes `<id>` macht eine Komponente zum Fehler. Ein Release ohne `version` (`Release::version` ist jetzt `Option`, Bruch gegenüber P1, nie veröffentlicht; ebenso `Size::bytes` als `Option<u64>` mit `Size::text` und `Size::from_text` statt `Size::new`), eine nicht lesbare Zahl und ein `<value>` ohne `key` stehen in `Component::warnings`. Geschrieben mit Hilfe von Claude (Anthropic).
