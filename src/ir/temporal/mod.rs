//! Component-based temporal construction, distinct from unary datatype casts.
mod operands;
use super::BindExpr;
use crate::BindingKind;

/// Typed component constructors for calendar and duration values.
///
/// Each component is an independent scalar expression. Optional `offset: None`
/// constructs an unzoned local calendar value, with no implicit timezone lookup.
/// A present offset expression that evaluates to undefined is distinct from an
/// omitted offset. Date-time-stamp construction always requires an offset.
///
/// The selected evaluator owns accepted component and offset value types,
/// ranges, calendar validity, normalization, duration sign rules, precision,
/// result datatype/encoding and undefined or operational-error behavior. This
/// model preserves opaque values and nested lazy expressions without parsing or
/// evaluating components. Structural order is the declared field order.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub enum TemporalConstructor {
    /// Construct an `xsd:duration` value from components.
    Duration {
        /// The years component expression.
        years: Box<BindExpr>,
        /// The months component expression.
        months: Box<BindExpr>,
        /// The days component expression.
        days: Box<BindExpr>,
        /// The hours component expression.
        hours: Box<BindExpr>,
        /// The minutes component expression.
        minutes: Box<BindExpr>,
        /// The seconds component expression.
        seconds: Box<BindExpr>,
    },
    /// Construct an `xsd:yearMonthDuration` value from components.
    YearMonthDuration {
        /// The years component expression.
        years: Box<BindExpr>,
        /// The months component expression.
        months: Box<BindExpr>,
    },
    /// Construct an `xsd:dayTimeDuration` value from components.
    DayTimeDuration {
        /// The days component expression.
        days: Box<BindExpr>,
        /// The hours component expression.
        hours: Box<BindExpr>,
        /// The minutes component expression.
        minutes: Box<BindExpr>,
        /// The seconds component expression.
        seconds: Box<BindExpr>,
    },
    /// Construct an `xsd:dateTime` value from components.
    DateTime {
        /// The year component expression.
        year: Box<BindExpr>,
        /// The month component expression.
        month: Box<BindExpr>,
        /// The day component expression.
        day: Box<BindExpr>,
        /// The hour component expression.
        hour: Box<BindExpr>,
        /// The minute component expression.
        minute: Box<BindExpr>,
        /// The second component expression.
        second: Box<BindExpr>,
        /// An explicit timezone offset, or `None` for an unzoned value.
        offset: Option<Box<BindExpr>>,
    },
    /// Construct an `xsd:dateTimeStamp` value from components.
    DateTimeStamp {
        /// The year component expression.
        year: Box<BindExpr>,
        /// The month component expression.
        month: Box<BindExpr>,
        /// The day component expression.
        day: Box<BindExpr>,
        /// The hour component expression.
        hour: Box<BindExpr>,
        /// The minute component expression.
        minute: Box<BindExpr>,
        /// The second component expression.
        second: Box<BindExpr>,
        /// The required explicit timezone-offset expression.
        offset: Box<BindExpr>,
    },
    /// Construct an `xsd:time` value from components.
    Time {
        /// The hour component expression.
        hour: Box<BindExpr>,
        /// The minute component expression.
        minute: Box<BindExpr>,
        /// The second component expression.
        second: Box<BindExpr>,
        /// An explicit timezone offset, or `None` for an unzoned value.
        offset: Option<Box<BindExpr>>,
    },
    /// Construct an `xsd:date` value from components.
    Date {
        /// The year component expression.
        year: Box<BindExpr>,
        /// The month component expression.
        month: Box<BindExpr>,
        /// The day component expression.
        day: Box<BindExpr>,
        /// An explicit timezone offset, or `None` for an unzoned value.
        offset: Option<Box<BindExpr>>,
    },
    /// Construct an `xsd:gDay` value from components.
    GDay {
        /// The day component expression.
        day: Box<BindExpr>,
        /// An explicit timezone offset, or `None` for an unzoned value.
        offset: Option<Box<BindExpr>>,
    },
    /// Construct an `xsd:gMonth` value from components.
    GMonth {
        /// The month component expression.
        month: Box<BindExpr>,
        /// An explicit timezone offset, or `None` for an unzoned value.
        offset: Option<Box<BindExpr>>,
    },
    /// Construct an `xsd:gMonthDay` value from components.
    GMonthDay {
        /// The month component expression.
        month: Box<BindExpr>,
        /// The day component expression.
        day: Box<BindExpr>,
        /// An explicit timezone offset, or `None` for an unzoned value.
        offset: Option<Box<BindExpr>>,
    },
    /// Construct an `xsd:gYearMonth` value from components.
    GYearMonth {
        /// The year component expression.
        year: Box<BindExpr>,
        /// The month component expression.
        month: Box<BindExpr>,
        /// An explicit timezone offset, or `None` for an unzoned value.
        offset: Option<Box<BindExpr>>,
    },
    /// Construct an `xsd:gYear` value from components.
    GYear {
        /// The year component expression.
        year: Box<BindExpr>,
        /// An explicit timezone offset, or `None` for an unzoned value.
        offset: Option<Box<BindExpr>>,
    },
}

impl TemporalConstructor {
    /// The exact component-construction capability, separate from unary casts.
    #[must_use]
    pub fn kind(&self) -> BindingKind {
        match self {
            Self::Duration { .. } => BindingKind::ConstructDuration,
            Self::YearMonthDuration { .. } => BindingKind::ConstructYearMonthDuration,
            Self::DayTimeDuration { .. } => BindingKind::ConstructDayTimeDuration,
            Self::DateTime { .. } => BindingKind::ConstructDateTime,
            Self::DateTimeStamp { .. } => BindingKind::ConstructDateTimeStamp,
            Self::Time { .. } => BindingKind::ConstructTime,
            Self::Date { .. } => BindingKind::ConstructDate,
            Self::GDay { .. } => BindingKind::ConstructGDay,
            Self::GMonth { .. } => BindingKind::ConstructGMonth,
            Self::GMonthDay { .. } => BindingKind::ConstructGMonthDay,
            Self::GYearMonth { .. } => BindingKind::ConstructGYearMonth,
            Self::GYear { .. } => BindingKind::ConstructGYear,
        }
    }
}
