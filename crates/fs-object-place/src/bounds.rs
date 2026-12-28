//! `Bounds`: a box on Earth (WGS 84) between four edges.
//!
//! Pattern: Value object – four named edges, valid on construction. Not two [`Place`](crate::Place)s: a place stores longitude 180
//! as -180, a box whose eastern edge is 180 must keep it. A western edge east of the eastern one means the box crosses the
//! antimeridian (RFC 7946 section 5.2).

use std::fmt;

use crate::PlaceProblem;

/// A number inside `-limit..=limit`; NaN and infinity are outside. `-0.0` is stored as `0.0`.
fn within(degrees: f64, limit: f64) -> Result<f64, PlaceProblem> {
    if (-limit..=limit).contains(&degrees) {
        Ok(degrees + 0.0)
    } else {
        Err(PlaceProblem::PlaceRange)
    }
}

/// A latitude in degrees, -90 to 90.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub struct Latitude(f64);

/// A longitude in degrees, -180 to 180 (both ends are kept as written: they are different edges of a box).
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub struct Longitude(f64);

impl Latitude {
    /// A checked latitude.
    ///
    /// # Errors
    /// `PlaceRange` outside -90..90 (NaN and infinity too).
    pub fn new(degrees: f64) -> Result<Self, PlaceProblem> {
        within(degrees, 90.0).map(Self)
    }

    /// The number, for the wire or a projection.
    #[must_use]
    pub fn degrees(self) -> f64 {
        self.0
    }
}

impl Longitude {
    /// A checked longitude.
    ///
    /// # Errors
    /// `PlaceRange` outside -180..180 (NaN and infinity too).
    pub fn new(degrees: f64) -> Result<Self, PlaceProblem> {
        within(degrees, 180.0).map(Self)
    }

    /// The number, for the wire or a projection.
    #[must_use]
    pub fn degrees(self) -> f64 {
        self.0
    }
}

/// The box between a western and an eastern, a southern and a northern edge.
#[derive(Clone, Copy, PartialEq)]
pub struct Bounds {
    west: Longitude,
    south: Latitude,
    east: Longitude,
    north: Latitude,
}

impl Bounds {
    /// A box from its four edges, in the order of a `GeoJSON` `bbox`.
    ///
    /// # Errors
    /// `BoxOrder` when the southern edge is north of the northern one. West greater than east is no error: the box crosses the
    /// antimeridian.
    pub fn new(
        west: Longitude,
        south: Latitude,
        east: Longitude,
        north: Latitude,
    ) -> Result<Self, PlaceProblem> {
        if south > north {
            return Err(PlaceProblem::BoxOrder);
        }
        Ok(Self {
            west,
            south,
            east,
            north,
        })
    }

    /// The box as boxes that do not cross the antimeridian: itself, or its part up to 180 and its part from -180.
    #[must_use]
    pub fn parts(&self) -> Vec<Self> {
        if self.west <= self.east {
            return vec![*self];
        }
        vec![
            Self {
                east: Longitude(180.0),
                ..*self
            },
            Self {
                west: Longitude(-180.0),
                ..*self
            },
        ]
    }

    /// Western edge.
    #[must_use]
    pub fn west(&self) -> Longitude {
        self.west
    }

    /// Southern edge.
    #[must_use]
    pub fn south(&self) -> Latitude {
        self.south
    }

    /// Eastern edge.
    #[must_use]
    pub fn east(&self) -> Longitude {
        self.east
    }

    /// Northern edge.
    #[must_use]
    pub fn north(&self) -> Latitude {
        self.north
    }
}

/// A box says where a person looks or is: like a [`Place`](crate::Place), no coordinate reaches a log through `Debug`.
impl fmt::Debug for Bounds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Bounds(<masked>)")
    }
}

impl fmt::Debug for Latitude {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Latitude(<masked>)")
    }
}

impl fmt::Debug for Longitude {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Longitude(<masked>)")
    }
}

impl fmt::Display for Bounds {
    /// `west,south,east,north`, the order of a `GeoJSON` `bbox` (RFC 7946 section 5).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{},{},{},{}",
            self.west.0, self.south.0, self.east.0, self.north.0
        )
    }
}
