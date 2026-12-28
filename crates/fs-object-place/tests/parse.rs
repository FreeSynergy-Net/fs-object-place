//! The pure parse: normal forms, ranges, and hostile input.

use fs_object_place::{Place, PlaceProblem};

#[test]
fn a_text_and_its_normal_form_are_one_value() {
    assert_eq!(
        Place::parse("geo:0,180").unwrap(),
        Place::parse("geo:0,-180").unwrap()
    );
    assert_eq!(
        Place::parse("geo:-0,-0").unwrap(),
        Place::parse("geo:0,0").unwrap()
    );
    assert_eq!(
        Place::parse("geo:0,180").unwrap().to_geo_uri(),
        "geo:0,-180"
    );
}

#[test]
fn height_and_uncertainty_round_trip() {
    let p = Place::parse(" geo:48.2,16.37,170;u=20 ").unwrap();
    assert_eq!(p.alt(), Some(170.0));
    assert_eq!(p.uncertainty(), Some(20.0));
    assert_eq!(Place::parse(&p.to_geo_uri()).unwrap(), p);
}

#[test]
fn a_foreign_parameter_is_dropped_and_another_system_refused() {
    assert_eq!(
        Place::parse("geo:1,2;foo=bar").unwrap().to_geo_uri(),
        "geo:1,2"
    );
    assert_eq!(
        Place::parse("geo:1,2;crs=other").unwrap_err(),
        PlaceProblem::BadPlace
    );
}

#[test]
fn refusals_have_stable_codes() {
    assert_eq!(Place::parse("  ").unwrap_err(), PlaceProblem::Empty);
    assert_eq!(
        Place::parse("48.2,16.3").unwrap_err(),
        PlaceProblem::BadPlace
    );
    assert_eq!(
        Place::parse("geo:91,0").unwrap_err(),
        PlaceProblem::PlaceRange
    );
    assert_eq!(
        Place::parse("geo:0,181").unwrap_err(),
        PlaceProblem::PlaceRange
    );
    assert_eq!(
        Place::new(f64::NAN, 0.0, None, None).unwrap_err(),
        PlaceProblem::OutOfRange
    );
    assert_eq!(
        Place::new(0.0, 0.0, None, Some(-1.0)).unwrap_err(),
        PlaceProblem::OutOfRange
    );
}

#[test]
fn a_huge_text_is_refused_before_it_is_looked_at() {
    let big = format!("geo:1,2;{}", "x".repeat(10_000));
    assert_eq!(Place::parse(&big).unwrap_err(), PlaceProblem::BadPlace);
}

#[test]
fn a_pole_has_longitude_zero() {
    assert_eq!(
        Place::parse("geo:90,45").unwrap(),
        Place::parse("geo:90,0").unwrap()
    );
    assert_eq!(
        Place::parse("geo:-90,-120").unwrap().to_geo_uri(),
        "geo:-90,0"
    );
}

/// Canary: no coordinate reaches a log through `Debug`.
#[test]
fn debug_never_prints_the_coordinate() {
    let p = Place::parse("geo:48.2010,16.3695").unwrap();
    let shown = format!("{p:?}");
    assert!(
        !shown.contains("48.2") && !shown.contains("16.36"),
        "{shown}"
    );
}

/// The bound is checked before trim and parse: 1024 bytes are looked at, 1025 are refused unread.
#[test]
fn the_raw_bound_is_exactly_1024_bytes() {
    let body = "geo:1,2;x=";
    let at = format!("{body}{}", "a".repeat(1024 - body.len()));
    assert_eq!(at.len(), 1024);
    assert!(Place::parse(&at).is_ok());
    let over = format!("{at}a");
    assert_eq!(Place::parse(&over).unwrap_err(), PlaceProblem::BadPlace);
}
