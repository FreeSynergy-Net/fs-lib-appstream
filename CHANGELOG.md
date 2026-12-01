# Changelog

Version = tag (number scheme 0.N.x: appending = x, a break = N). No tag is set by the work branch.

## 0.1.0 (unveröffentlicht, P1 Schnittstelle / unreleased, P1 interface)

### English

- First version, interface only: port `Metainfo` (`read_collection`, `read_component`) and the types of the format view (`Collection`, `Component`, `ComponentKind` with `Other`, `Translated`, `Custom` multi-map, `Release`, `Artifact`, `Icon`, `Screenshot`, `Image`, `Relation`/`RelationItem`/`Compare`, `ComponentError`, `ReadError`). Growing types are `#[non_exhaustive]` with constructors. No reading logic yet (comes with the move of the roxmltree reader).
- `publish = ["freesynergy"]`; no `Cargo.lock` committed (library); CI pins are fs-release ec349bdb.
- Written with the help of Claude (Anthropic).

### Deutsch

- Erste Fassung, nur Schnittstelle: Port `Metainfo` und die Typen der Format-Sicht; noch keine Leselogik (kommt mit dem Umzug des roxmltree-Lesers). Geschrieben mit Hilfe von Claude (Anthropic).
