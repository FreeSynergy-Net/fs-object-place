# fs-object-place

The place (a point on Earth, WGS 84, written as a `geo:` URI, RFC 5870) as a value kind of the object contract (`fs-core-objects`). The crate brings the kind `PlaceKind`, its value type `Place` and its refusal `PlaceProblem`. An object is made only through the contract: `Object::<PlaceKind>::make(id, "geo:48.2010,16.3695")`.

The kind declares: marking `Sensitive` (where a person is, is private), sight owner, AI ceiling read as declared (the contract still forces none for a masked kind until the per-record, expiring consent and the host check exist). A change of any of them is a change of the kind (the golden row in `tests/declaration.rs`). The coordinate carries latitude, longitude, optional height and optional uncertainty; a text and its normal form are one value.

Not here: names, addresses, shapes, tiles and zoom (the map module). The crate depends on `fs-core-objects` only. It is a value kind, not a file format.

AI participation: written with Claude Sonnet 5.5.
