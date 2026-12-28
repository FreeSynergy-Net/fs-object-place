//! `PlaceProblem`: why typed text is not a place.
//!
//! Pattern: Value object – a plain code, no sentence (texts are text objects). No `Deserialize`: it is not a stored form.

/// Why typed text is not a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PlaceProblem {
    /// Nothing typed.
    Empty,
    /// Not a `geo:` URI, or another coordinate system than WGS 84.
    BadPlace,
    /// Latitude outside -90..90 or longitude outside -180..180.
    PlaceRange,
    /// A number that is not finite, or a negative uncertainty.
    OutOfRange,
    /// A box whose southern edge is north of its northern one.
    BoxOrder,
}

impl PlaceProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::BadPlace => "BadPlace",
            Self::PlaceRange => "PlaceRange",
            Self::OutOfRange => "OutOfRange",
            Self::BoxOrder => "BoxOrder",
        }
    }
}

impl std::fmt::Display for PlaceProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for PlaceProblem {}
