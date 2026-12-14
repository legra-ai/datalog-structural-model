//! Exhaustive traversal of required components and optional offsets.
use super::TemporalConstructor;
use crate::BindExpr;
impl TemporalConstructor {
    pub(crate) fn operands(&self) -> impl Iterator<Item = &BindExpr> {
        // bounded: at most seven declared scalar component/offset expressions.
        let operands: [Option<&BindExpr>; 7] = match self {
            Self::Duration {
                years,
                months,
                days,
                hours,
                minutes,
                seconds,
            } => [
                Some(years.as_ref()),
                Some(months.as_ref()),
                Some(days.as_ref()),
                Some(hours.as_ref()),
                Some(minutes.as_ref()),
                Some(seconds.as_ref()),
                None,
            ],
            Self::YearMonthDuration { years, months } => [
                Some(years.as_ref()),
                Some(months.as_ref()),
                None,
                None,
                None,
                None,
                None,
            ],
            Self::DayTimeDuration {
                days,
                hours,
                minutes,
                seconds,
            } => [
                Some(days.as_ref()),
                Some(hours.as_ref()),
                Some(minutes.as_ref()),
                Some(seconds.as_ref()),
                None,
                None,
                None,
            ],
            Self::DateTime {
                year,
                month,
                day,
                hour,
                minute,
                second,
                offset,
            } => [
                Some(year.as_ref()),
                Some(month.as_ref()),
                Some(day.as_ref()),
                Some(hour.as_ref()),
                Some(minute.as_ref()),
                Some(second.as_ref()),
                offset.as_deref(),
            ],
            Self::DateTimeStamp {
                year,
                month,
                day,
                hour,
                minute,
                second,
                offset,
            } => [
                Some(year.as_ref()),
                Some(month.as_ref()),
                Some(day.as_ref()),
                Some(hour.as_ref()),
                Some(minute.as_ref()),
                Some(second.as_ref()),
                Some(offset.as_ref()),
            ],
            Self::Time {
                hour,
                minute,
                second,
                offset,
            } => [
                Some(hour.as_ref()),
                Some(minute.as_ref()),
                Some(second.as_ref()),
                offset.as_deref(),
                None,
                None,
                None,
            ],
            Self::Date {
                year,
                month,
                day,
                offset,
            } => [
                Some(year.as_ref()),
                Some(month.as_ref()),
                Some(day.as_ref()),
                offset.as_deref(),
                None,
                None,
                None,
            ],
            Self::GDay { day, offset } => [
                Some(day.as_ref()),
                offset.as_deref(),
                None,
                None,
                None,
                None,
                None,
            ],
            Self::GMonth { month, offset } => [
                Some(month.as_ref()),
                offset.as_deref(),
                None,
                None,
                None,
                None,
                None,
            ],
            Self::GMonthDay { month, day, offset } => [
                Some(month.as_ref()),
                Some(day.as_ref()),
                offset.as_deref(),
                None,
                None,
                None,
                None,
            ],
            Self::GYearMonth {
                year,
                month,
                offset,
            } => [
                Some(year.as_ref()),
                Some(month.as_ref()),
                offset.as_deref(),
                None,
                None,
                None,
                None,
            ],
            Self::GYear { year, offset } => [
                Some(year.as_ref()),
                offset.as_deref(),
                None,
                None,
                None,
                None,
                None,
            ],
        };
        operands.into_iter().flatten()
    }
    pub(crate) fn into_operands(self) -> impl Iterator<Item = BindExpr> {
        // bounded: at most seven declared scalar component/offset expressions.
        let operands: [Option<Box<BindExpr>>; 7] = match self {
            Self::Duration {
                years,
                months,
                days,
                hours,
                minutes,
                seconds,
            } => [
                Some(years),
                Some(months),
                Some(days),
                Some(hours),
                Some(minutes),
                Some(seconds),
                None,
            ],
            Self::YearMonthDuration { years, months } => {
                [Some(years), Some(months), None, None, None, None, None]
            }
            Self::DayTimeDuration {
                days,
                hours,
                minutes,
                seconds,
            } => [
                Some(days),
                Some(hours),
                Some(minutes),
                Some(seconds),
                None,
                None,
                None,
            ],
            Self::DateTime {
                year,
                month,
                day,
                hour,
                minute,
                second,
                offset,
            } => [
                Some(year),
                Some(month),
                Some(day),
                Some(hour),
                Some(minute),
                Some(second),
                offset,
            ],
            Self::DateTimeStamp {
                year,
                month,
                day,
                hour,
                minute,
                second,
                offset,
            } => [
                Some(year),
                Some(month),
                Some(day),
                Some(hour),
                Some(minute),
                Some(second),
                Some(offset),
            ],
            Self::Time {
                hour,
                minute,
                second,
                offset,
            } => [
                Some(hour),
                Some(minute),
                Some(second),
                offset,
                None,
                None,
                None,
            ],
            Self::Date {
                year,
                month,
                day,
                offset,
            } => [Some(year), Some(month), Some(day), offset, None, None, None],
            Self::GDay { day, offset } => [Some(day), offset, None, None, None, None, None],
            Self::GMonth { month, offset } => [Some(month), offset, None, None, None, None, None],
            Self::GMonthDay { month, day, offset } => {
                [Some(month), Some(day), offset, None, None, None, None]
            }
            Self::GYearMonth {
                year,
                month,
                offset,
            } => [Some(year), Some(month), offset, None, None, None, None],
            Self::GYear { year, offset } => [Some(year), offset, None, None, None, None, None],
        };
        operands.into_iter().flatten().map(|operand| *operand)
    }
}
