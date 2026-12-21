# Open work – fs-lib-appstream

Open items for this repo (a library). Done = tick the line in the same commit that does the work.

- [x] 21.12. reader delivers everything AppStream carries (developer, categories, keywords, launchables, bundles, all provides, content rating, languages, description blocks, all icon and image kinds, foreign part for unknown elements), limits as data (IC-0b of CUT-installer-catalog.md); 0.1.1 on branch `unreviewed/ic-0b`, review row and tag open
- [ ] 21.12. writer for AppStream collection XML (no crate both reads and writes it): write with quick-xml, prove byte-stable output (FEATURES-OFFEN.md:736)
- [ ] 21.12. total version order for AppStream releases (`VersionOrder` object; rpmvercmp differs from AppStream `as_vercmp`)
- [ ] 21.12. Library has no writer and no head-only read · the exchange write returns NotWritable, byte-stable write waits for a later step; a head-only read needs a new XML dependency (quick-xml) to find the root tag, to be dropped when the library gets a head-only read
- [ ] 21.12. Check again when appstream 0.3 is on crates.io: does the reader behind the port read metainfo through the crate · proposed repo: fs-lib-appstream (not in the repo list)
- [ ] 21.12. Library fs-lib-appstream review items (see review REVIEW-lib-appstream-p1p2.md) · Mutants survive for location, supports, timestamp, release description, image kind and width; keep date and timestamp separate; keep unknown kind elements or decide not to
- [ ] 21.12. Library fs-lib-appstream: flat_text without roxmltree binding, and reader() factory instead of adapter name
- [ ] 21.12. Upstream proposal for the appstream crate (service type, custom, requires) · a draft exists; to be sent as a copy block from a personal profile, never through gh or a bot
- [ ] 21.12. Comparison tests against the appstreamcli reference tool · cover edge cases; the reference is used only in tests, with no C dependency in the crate
- [ ] 21.12. Publish fs-lib-appstream on crates.io · check README and crate metadata first
