//! Explicit timezone adjustment operands, independent of ambient context.
use super::BindExpr;

/// A temporal value and an optional target-timezone expression.
///
/// No target means remove the offset while preserving the local value. A
/// present target is evaluated as a timezone: attach it to an unzoned value,
/// or adjust a zoned value while preserving its instant. A present expression
/// that is undefined is not an instruction to remove the offset.
///
/// Source adapters whose omitted argument uses an implicit timezone must supply
/// that timezone explicitly. This model never reads process or session timezone
/// state. The evaluator owns supported temporal types, target-offset validation,
/// precision, value encoding and undefined-result handling.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimezoneAdjustment {
    value: Box<BindExpr>,
    timezone: Option<Box<BindExpr>>,
}

impl TimezoneAdjustment {
    /// Construct an explicit adjustment or local-value timezone removal.
    #[must_use]
    pub fn new(value: BindExpr, timezone: Option<BindExpr>) -> Self {
        Self {
            value: Box::new(value),
            timezone: timezone.map(Box::new),
        }
    }

    /// The temporal value expression.
    #[must_use]
    pub fn value(&self) -> &BindExpr {
        &self.value
    }

    /// The target-timezone expression, or `None` for offset removal.
    #[must_use]
    pub fn timezone(&self) -> Option<&BindExpr> {
        self.timezone.as_deref()
    }

    pub(crate) fn operands(&self) -> impl Iterator<Item = &BindExpr> {
        std::iter::once(self.value()).chain(self.timezone())
    }
}
