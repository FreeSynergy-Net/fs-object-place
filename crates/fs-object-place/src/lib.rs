//! Pattern: Value kind of the object contract – the place as a kind of object (`PlaceKind`), with its value type [`Place`] and its
//! refusal [`PlaceProblem`].
//!
//! A place is a point on Earth (WGS 84) written as a `geo:` URI (RFC 5870). Where a person is, is private (ADR 0029), so the kind
//! takes the strict values of the contract: marking `Sensitive`, sight owner only (a wider sight is the person's choice per field in
//! a composite) and an AI ceiling of none (the contract forces none for every masked kind). A change of any of the three is a change of the kind: the golden row in
//! `tests/declaration.rs` turns red and forces the `VERSION` step in the same head.
//!
//! The crate also holds the box [`Bounds`] (four checked edges; a box may cross the antimeridian). Not here: a name, an address, a shape
//! (lines, areas), tiles and zoom (those belong to the map module and the tile object). The crate depends on `fs-object`
//! only: no other FreeSynergy crate.

mod bounds;
mod kind;
mod place;
mod problem;

pub use bounds::{Bounds, Latitude, Longitude};
pub use kind::PlaceKind;
pub use place::Place;
pub use problem::PlaceProblem;
