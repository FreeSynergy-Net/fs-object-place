//! `Place`: a point on Earth (WGS 84) as a `geo:` URI (RFC 5870).
//!
//! Pattern: Value object (valid on construction; equal values are equal bit for bit) and Adapter over the free crate `geo-uri` for
//! reading RFC 5870. Only the coordinate: latitude, longitude, optional height and optional uncertainty. Latitude comes first
//! (ISO 6709, RFC 5870). A text and its normal form are one value: `geo:0,180` is `geo:0,-180`, `geo:-0,-0` is `geo:0,0`; a parameter
//! other than `u=` is dropped; only WGS 84 is read (the only system RFC 5870 defines).

use std::hash::{Hash, Hasher};
use std::str::FromStr;

use geo_uri::GeoUri;

use crate::PlaceProblem;

/// The longest raw text (before trimming) that is looked at: no place text is near this long.
const RAW_LIMIT: usize = 1024;

/// A point on Earth in WGS 84. Always valid: NaN and infinity never get in, `-0.0` is stored as `0.0`, longitude 180 is stored as
/// -180, so equality and hash by the bits of the numbers are exact.
#[derive(Clone, Copy)]
pub struct Place {
    lat: f64,
    lon: f64,
    alt: Option<f64>,
    uncertainty: Option<f64>,
}

/// `-0.0 + 0.0` is `0.0` (IEEE 754): one zero, so the bits of equal numbers are equal.
fn zero_fix(x: f64) -> f64 {
    x + 0.0
}

impl Place {
    /// Make a place from numbers, checking every one.
    ///
    /// # Errors
    /// `OutOfRange` (NaN or infinity anywhere, or a negative uncertainty), `PlaceRange` (latitude outside -90..90 or longitude
    /// outside -180..180).
    pub fn new(
        lat: f64,
        lon: f64,
        alt: Option<f64>,
        uncertainty: Option<f64>,
    ) -> Result<Self, PlaceProblem> {
        let all_finite = lat.is_finite()
            && lon.is_finite()
            && alt.is_none_or(f64::is_finite)
            && uncertainty.is_none_or(f64::is_finite);
        if !all_finite || uncertainty.is_some_and(|u| u < 0.0) {
            return Err(PlaceProblem::OutOfRange);
        }
        if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
            return Err(PlaceProblem::PlaceRange);
        }
        // RFC 5870: at a pole the longitude means nothing and is written 0, so the text of a pole is one value.
        let lon = if lat.abs().to_bits() == 90.0_f64.to_bits() {
            0.0
        } else if lon.to_bits() == 180.0_f64.to_bits() {
            -180.0
        } else {
            lon
        };
        Ok(Self {
            lat: zero_fix(lat),
            lon: zero_fix(lon),
            alt: alt.map(zero_fix),
            uncertainty: uncertainty.map(zero_fix),
        })
    }

    /// From a `geo:` URI as typed (spaces around it do not matter): the ONE pure parse; the check of the kind calls it. It makes a
    /// VALUE for those who only need the point; an OBJECT still comes only through the contract (`Object::<PlaceKind>::make`).
    ///
    /// # Errors
    /// `Empty`, `BadPlace` (not a `geo:` URI, a longer text than a place needs, or another coordinate system), `PlaceRange`,
    /// `OutOfRange`.
    pub fn parse(typed: &str) -> Result<Self, PlaceProblem> {
        // bound the work first: nothing may trim or parse a megabyte
        if typed.len() > RAW_LIMIT {
            return Err(PlaceProblem::BadPlace);
        }
        let t = typed.trim();
        if t.is_empty() {
            return Err(PlaceProblem::Empty);
        }
        let uri = GeoUri::from_str(t).map_err(|e| match e {
            geo_uri::Error::OutOfRangeLatitude | geo_uri::Error::OutOfRangeLongitude => {
                PlaceProblem::PlaceRange
            }
            geo_uri::Error::OutOfRangeUncertainty => PlaceProblem::OutOfRange,
            _ => PlaceProblem::BadPlace,
        })?;
        Self::new(
            uri.latitude(),
            uri.longitude(),
            uri.altitude(),
            uri.uncertainty(),
        )
    }

    /// Latitude in degrees, -90 to 90.
    #[must_use]
    pub fn lat(&self) -> f64 {
        self.lat
    }

    /// Longitude in degrees, -180 (included) to 180 (excluded).
    #[must_use]
    pub fn lon(&self) -> f64 {
        self.lon
    }

    /// Height in metres above the WGS 84 ellipsoid, if known.
    #[must_use]
    pub fn alt(&self) -> Option<f64> {
        self.alt
    }

    /// Uncertainty in metres, if known.
    #[must_use]
    pub fn uncertainty(&self) -> Option<f64> {
        self.uncertainty
    }

    /// The `geo:` URI (RFC 5870): `geo:<lat>,<lon>[,<alt>][;u=<uncertainty>]`. Reading it back gives the same place.
    #[must_use]
    pub fn to_geo_uri(&self) -> String {
        let alt = self.alt.map_or_else(String::new, |a| format!(",{a}"));
        let unc = self
            .uncertainty
            .map_or_else(String::new, |u| format!(";u={u}"));
        format!("geo:{},{}{alt}{unc}", self.lat, self.lon)
    }

    fn bits(&self) -> [u64; 4] {
        let o = |x: Option<f64>| x.map_or(u64::MAX, f64::to_bits);
        [
            self.lat.to_bits(),
            self.lon.to_bits(),
            o(self.alt),
            o(self.uncertainty),
        ]
    }
}

/// A place is where a person may be: the bare `Debug` (a log line, a panic text) never prints a coordinate.
impl std::fmt::Debug for Place {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Place(<masked>)")
    }
}

impl PartialEq for Place {
    fn eq(&self, other: &Self) -> bool {
        self.bits() == other.bits()
    }
}

impl Eq for Place {}

impl Hash for Place {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.bits().hash(state);
    }
}
