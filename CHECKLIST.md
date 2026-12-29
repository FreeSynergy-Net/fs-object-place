# Open work – fs-object-place

- [ ] 28.12. First push: the repo is created by the user; then `fs-ci repo-init` with the tool ref of that day (the workflow files here are copies of the sister kind crate and name this repo; check the pin).
- [ ] 28.12. Lock against the index: `Cargo.lock` is a copy of the sister crate's lock plus `geo-uri`; regenerate it against the index when `fs-core-objects` 0.11.0 is indexed.
- [ ] 28.12. The declaration is the strict one (marking `Sensitive`, sight `Owner`, AI ceiling `Read` as declared, forced to none by the contract for a masked kind) because a place is where a person is (ADR 0029). Confirm or loosen before the first release; a change is a `VERSION` step.
- [ ] 28.12. Consumers move in the same wave, no wrapper: `fs-kernel-types` `Place` and `GeoPoint` (deleted at count 0), the map module (`fs-module-map` H1/H2: centre and two corners become place fields), `fs-module-place`.
- [ ] 28.12. The wasm32 check; the line for this crate in the wasm crate list of the release tool.
- [ ] 28.12. Doors row: a kind crate depends only on `fs-core-objects`, never on another kernel crate, also not as a dev-dependency.
- [ ] 28.12. Release 0.1.0 after the rows; the org repo and the allowed-sources line are made by their owners.
- [ ] 28.12. a coarse read of a place for AI seats and shares is a later decision of the map module's sheet, not of this kind. A public place (a venue) becomes a separate kind that HOLDS a place value; `place` is never loosened.
- [ ] 28.12. AI ceiling: the constant is `Read` (contact data: Sensitive / Owner / AI Read with the owner's consent per record, default no). The ceiling takes effect only after the host read check and the consent; floors: the consent of a place or tile always expires, is per record, and never covers all of other people's contact data at once. Until then `fs-core-objects` 0.11.0 forces none for a masked kind and the golden row asserts both (the constant and the declaration).
- [ ] 29.12. Before the first tag: `release.yml` is pinned to tool 20f5a8d9, but the tool accepts only the release signer d31aa75d: name d31aa75d in the release workflow before any tag.
- [ ] 29.12. Regenerate `Cargo.lock` against the registry once `fs-core-objects` 0.11.0 (and `fs-object-place` 0.1.0 for the tile crate) are indexed; until then only the source lines moved. The landing head carries no `.fs/ci-patch.toml`.
