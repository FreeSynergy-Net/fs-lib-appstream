# Changelog

Version = tag (number scheme 0.N.x: appending = x, a break = N). No tag is set by the work branch.

## 0.1.0 (unveröffentlicht, P1 Schnittstelle + P2 Leser / unreleased, P1 interface + P2 reader)

### English

- First version: port `Metainfo` (`read_collection`, `read_component`) and the types of the format view (`Collection`, `Component`, `ComponentKind` with `Other`, `Translated`, `Custom` multi-map, `Release`, `Artifact`, `Icon`, `Screenshot`, `Image`, `Relation`/`RelationItem`/`Compare`, `ComponentError`, `ReadError`). Growing types are `#[non_exhaustive]` with constructors. `RoxmltreeMetainfo` reads a collection (root attributes `fs-serial`/`fs-expires`, partial loading with one error per broken component, open kinds such as `service`) and a single metainfo; `flat_text` for markup. Reading logic moved from `fs-packages-catalog` 561ebfb4888303bbb68583df8cff9ae7830eb35d (format level only), roxmltree 0.21; tests from its pure XML cases plus an excerpt of the real catalog (e64ce1b).
- A component fails only when it has no `<id>`. A release without `version` (`Release::version` is an `Option`, a change against the P1 interface that was never released), a `<size>`, `width` or `height` that is not a number (kept as text: `Size::text`, `other_attributes`) and a `<value>` without `key` (skipped) do not hide the component or its other releases; they are named in `Component::warnings`. Same as `fs-packages-catalog` 561ebfb (`entry.rs`: a bad old release does not hide the others).
- `publish = ["freesynergy"]`; no `Cargo.lock` committed (library); CI pins are fs-release ec349bdb.
- Written with the help of Claude (Anthropic).

### Deutsch

- Erste Fassung, nur Schnittstelle: Port `Metainfo` und die Typen der Format-Sicht; dazu der Leser `RoxmltreeMetainfo` (aus `fs-packages-catalog` 561ebfb, nur Format-Ebene). Geschrieben mit Hilfe von Claude (Anthropic).
