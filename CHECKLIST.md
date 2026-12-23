# Open work – fs-lib-appstream

Open items for this repo (a library). Done = tick the line in the same commit that does the work.

- [x] 21.12. reader delivers everything AppStream carries (developer, categories, keywords, launchables, bundles, all provides, content rating, languages, description blocks, all icon and image kinds, foreign part for unknown elements), limits as data (IC-0b of CUT-installer-catalog.md); 0.1.1 on branch `unreviewed/ic-0b`, review row and tag open
- [ ] 21.12. writer for AppStream collection XML (no crate both reads and writes it): write with quick-xml, prove byte-stable output (FEATURES-OFFEN.md:736)
- [ ] 21.12. total version order for AppStream releases (`VersionOrder` object; rpmvercmp differs from AppStream `as_vercmp`)
- [ ] 21.12. Library has no writer and no head-only read · the exchange write returns NotWritable, byte-stable write waits for a later step; a head-only read needs a new XML dependency (quick-xml) to find the root tag, to be dropped when the library gets a head-only read
- [ ] 21.12. Check again when appstream 0.3 is on crates.io: does the reader behind the port read metainfo through the crate · proposed repo: fs-lib-appstream (not in the repo list)
- [ ] 21.12. Library fs-lib-appstream review items (see review REVIEW-lib-appstream-p1p2.md) · Mutants survive for location, supports, timestamp, release description, image kind and width; keep date and timestamp separate; keep unknown kind elements or decide not to
- [ ] 21.12. Library fs-lib-appstream: flat_text without roxmltree binding, and reader() factory instead of adapter name

## Cards from the old central list (audit 23.12.2026; triage by the owner)

### Programs (6)
- [ ] Fix the review points of fs-lib-appstream v0.1.0: surviving mutants, date and timestamp kept apart, unknown elements, homepage links to the new org, ADR name.

### Scaffold and blueprint (2)
- [ ] Owner step: publish fs-lib-appstream to crates.io after checking its README and Cargo metadata, using the copy block prepared for you.
- [ ] Add edge-case comparison tests against appstreamcli as a test-only reference; keep C out of the crate and report a missing tool to the owner.
- [ ] Check the three appstream patches (custom, service, relations) against upstream master without pushing; the owner decides on sending.
- [ ] Owner step: send the appstream patches in order (custom, service, relations), each only after the previous one is answered or merged.
- [ ] Revisit when appstream 0.3 is on crates.io: check whether the reader behind the port can move to that crate.
- [ ] Build the AppStream collection XML writer in fs-lib-appstream with quick-xml and head-only reads, and prove byte-stable output.
- [ ] 23.12. tests/appstreamcli.rs is a SIGNAL, not a gate: it runs only where `appstreamcli` is installed and says "comparison skipped" otherwise (a skip is green, so green does not prove compared); the CI check runner has the tool (AppStream 1.1.x, quotes scalars in its YAML), the local machine has 1.1.3; the YAML is read by a line matcher: pin the tool version or move to a real YAML reader if it breaks again
