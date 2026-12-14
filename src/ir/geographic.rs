//! Explicit coordinate roles for a geographic distance expression.
use super::BindExpr;

/// Two latitude/longitude pairs in decimal degrees, with a distance in metres.
///
/// The selected evaluator computes great-circle distance using the Haversine
/// formula. It owns the Earth-radius parameter, numeric operand types, latitude
/// and longitude range validation, precision, result datatype and encoding, and
/// undefined-result handling. This transport model neither parses coordinates
/// nor evaluates the formula. Operand order remains structural even when a
/// selected value-level distance function is symmetric.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeographicDistance {
    latitude_a: Box<BindExpr>,
    longitude_a: Box<BindExpr>,
    latitude_b: Box<BindExpr>,
    longitude_b: Box<BindExpr>,
}

impl GeographicDistance {
    /// Construct a distance expression from two ordered coordinate pairs.
    #[must_use]
    pub fn new(
        latitude_a: BindExpr,
        longitude_a: BindExpr,
        latitude_b: BindExpr,
        longitude_b: BindExpr,
    ) -> Self {
        Self {
            latitude_a: Box::new(latitude_a),
            longitude_a: Box::new(longitude_a),
            latitude_b: Box::new(latitude_b),
            longitude_b: Box::new(longitude_b),
        }
    }

    /// The first point's latitude in decimal degrees.
    #[must_use]
    pub fn latitude_a(&self) -> &BindExpr {
        &self.latitude_a
    }

    /// The first point's longitude in decimal degrees.
    #[must_use]
    pub fn longitude_a(&self) -> &BindExpr {
        &self.longitude_a
    }

    /// The second point's latitude in decimal degrees.
    #[must_use]
    pub fn latitude_b(&self) -> &BindExpr {
        &self.latitude_b
    }

    /// The second point's longitude in decimal degrees.
    #[must_use]
    pub fn longitude_b(&self) -> &BindExpr {
        &self.longitude_b
    }

    pub(crate) fn operands(&self) -> [&BindExpr; 4] {
        // bounded: exactly four coordinate expressions in their declared order.
        [
            self.latitude_a(),
            self.longitude_a(),
            self.latitude_b(),
            self.longitude_b(),
        ]
    }
    pub(crate) fn into_operands(self) -> [BindExpr; 4] {
        [
            *self.latitude_a,
            *self.longitude_a,
            *self.latitude_b,
            *self.longitude_b,
        ]
    }
}
