//! The box: edges, the antimeridian, the masked `Debug`.

use fs_object_place::{Bounds, Latitude, Longitude, PlaceProblem};

fn lon(d: f64) -> Longitude {
    Longitude::new(d).unwrap()
}
fn lat(d: f64) -> Latitude {
    Latitude::new(d).unwrap()
}

#[test]
fn edges_are_checked() {
    assert_eq!(Latitude::new(91.0).unwrap_err(), PlaceProblem::PlaceRange);
    assert_eq!(
        Longitude::new(f64::NAN).unwrap_err(),
        PlaceProblem::PlaceRange
    );
    assert!(Longitude::new(180.0).is_ok() && Longitude::new(-180.0).is_ok());
}

#[test]
fn south_north_order_is_refused_west_east_is_not() {
    assert_eq!(
        Bounds::new(lon(0.0), lat(10.0), lon(5.0), lat(5.0)).unwrap_err(),
        PlaceProblem::BoxOrder
    );
    let across = Bounds::new(lon(170.0), lat(-10.0), lon(-170.0), lat(10.0)).unwrap();
    let parts = across.parts();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].east().degrees(), 180.0);
    assert_eq!(parts[1].west().degrees(), -180.0);
}

#[test]
fn a_plain_box_is_one_part_and_shows_as_a_bbox() {
    let b = Bounds::new(lon(5.0), lat(47.0), lon(15.0), lat(55.0)).unwrap();
    assert_eq!(b.parts().len(), 1);
    assert_eq!(b.to_string(), "5,47,15,55");
}

#[test]
fn debug_never_prints_an_edge() {
    let b = Bounds::new(lon(5.5), lat(47.5), lon(15.5), lat(55.5)).unwrap();
    let shown = format!("{b:?} {:?} {:?}", b.west(), b.north());
    assert!(
        !shown.contains("47.5") && !shown.contains("15.5"),
        "{shown}"
    );
}
