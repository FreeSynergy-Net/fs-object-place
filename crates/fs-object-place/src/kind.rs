//! `PlaceKind`: the kind of object "place".
//!
//! Pattern: Template method with a sealed call – the kind brings its check, only the contract (`Object::make`) calls it.

use fs_core_objects::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{Place, PlaceProblem};

/// The kind of object "place". Make one with `Object::<PlaceKind>::make(id, "geo:48.2010,16.3695")`.
#[derive(Clone, Copy, Debug)]
pub struct PlaceKind;

impl Declared for PlaceKind {
    const NAME: &'static str = "place";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Sensitive;
    const SIGHT: Sight = Sight::Owner;
    const AI_CEILING: AiCeiling = AiCeiling::Read;
}

impl Kind for PlaceKind {
    type Value = Place;
    type Problem = PlaceProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<Place, PlaceProblem> {
        Place::parse(raw)
    }

    fn text(value: &Place) -> String {
        value.to_geo_uri()
    }
}
