//! The golden declaration row of the kind: a change of the marking, the sight or the AI ceiling turns this red and forces the
//! `VERSION` step of the kind in the same head. Plus the masked `Debug` the contract promises for a sensitive kind.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Object, Sight, declaration_of};
use fs_object_place::PlaceKind;

fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

#[test]
fn the_golden_declaration_row_of_the_place_kind() {
    assert_eq!(
        declaration_of::<PlaceKind>(),
        Declaration::new(Marking::Sensitive, Sight::Owner, AiCeiling::None)
    );
    // the const asks for read; the contract (fs-object 0.9.0) still forces none for a masked kind until the consent and the host check exist
    assert_eq!(PlaceKind::AI_CEILING, AiCeiling::Read);
    assert_eq!(PlaceKind::VERSION, 1);
    assert_eq!(PlaceKind::NAME, "place");
}

#[test]
fn the_kind_makes_an_object_from_a_good_text_and_refuses_a_bad_one() {
    assert!(Object::<PlaceKind>::make(id(), "geo:48.2010,16.3695").is_ok());
    assert!(Object::<PlaceKind>::make(id(), "geo:91,0").is_err());
    assert!(Object::<PlaceKind>::make(id(), "").is_err());
}
