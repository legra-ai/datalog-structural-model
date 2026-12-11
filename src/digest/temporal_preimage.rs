//! Fixed temporal constructor tags and declared component order.
use super::{domain::CanonicalPreimage, sink::PreimageSink};
use crate::TemporalConstructor;
impl CanonicalPreimage for TemporalConstructor {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        match self {
            Self::Duration {
                years,
                months,
                days,
                hours,
                minutes,
                seconds,
            } => {
                sink.tag(0);
                years.write_preimage(sink);
                months.write_preimage(sink);
                days.write_preimage(sink);
                hours.write_preimage(sink);
                minutes.write_preimage(sink);
                seconds.write_preimage(sink);
            }
            Self::YearMonthDuration { years, months } => {
                sink.tag(1);
                years.write_preimage(sink);
                months.write_preimage(sink);
            }
            Self::DayTimeDuration {
                days,
                hours,
                minutes,
                seconds,
            } => {
                sink.tag(2);
                days.write_preimage(sink);
                hours.write_preimage(sink);
                minutes.write_preimage(sink);
                seconds.write_preimage(sink);
            }
            Self::DateTime {
                year,
                month,
                day,
                hour,
                minute,
                second,
                offset,
            } => {
                sink.tag(3);
                year.write_preimage(sink);
                month.write_preimage(sink);
                day.write_preimage(sink);
                hour.write_preimage(sink);
                minute.write_preimage(sink);
                second.write_preimage(sink);
                match offset {
                    None => sink.tag(0),
                    Some(value) => {
                        sink.tag(1);
                        value.write_preimage(sink);
                    }
                }
            }
            Self::DateTimeStamp {
                year,
                month,
                day,
                hour,
                minute,
                second,
                offset,
            } => {
                sink.tag(4);
                year.write_preimage(sink);
                month.write_preimage(sink);
                day.write_preimage(sink);
                hour.write_preimage(sink);
                minute.write_preimage(sink);
                second.write_preimage(sink);
                offset.write_preimage(sink);
            }
            Self::Time {
                hour,
                minute,
                second,
                offset,
            } => {
                sink.tag(5);
                hour.write_preimage(sink);
                minute.write_preimage(sink);
                second.write_preimage(sink);
                match offset {
                    None => sink.tag(0),
                    Some(value) => {
                        sink.tag(1);
                        value.write_preimage(sink);
                    }
                }
            }
            Self::Date {
                year,
                month,
                day,
                offset,
            } => {
                sink.tag(6);
                year.write_preimage(sink);
                month.write_preimage(sink);
                day.write_preimage(sink);
                match offset {
                    None => sink.tag(0),
                    Some(value) => {
                        sink.tag(1);
                        value.write_preimage(sink);
                    }
                }
            }
            Self::GDay { day, offset } => {
                sink.tag(7);
                day.write_preimage(sink);
                match offset {
                    None => sink.tag(0),
                    Some(value) => {
                        sink.tag(1);
                        value.write_preimage(sink);
                    }
                }
            }
            Self::GMonth { month, offset } => {
                sink.tag(8);
                month.write_preimage(sink);
                match offset {
                    None => sink.tag(0),
                    Some(value) => {
                        sink.tag(1);
                        value.write_preimage(sink);
                    }
                }
            }
            Self::GMonthDay { month, day, offset } => {
                sink.tag(9);
                month.write_preimage(sink);
                day.write_preimage(sink);
                match offset {
                    None => sink.tag(0),
                    Some(value) => {
                        sink.tag(1);
                        value.write_preimage(sink);
                    }
                }
            }
            Self::GYearMonth {
                year,
                month,
                offset,
            } => {
                sink.tag(10);
                year.write_preimage(sink);
                month.write_preimage(sink);
                match offset {
                    None => sink.tag(0),
                    Some(value) => {
                        sink.tag(1);
                        value.write_preimage(sink);
                    }
                }
            }
            Self::GYear { year, offset } => {
                sink.tag(11);
                year.write_preimage(sink);
                match offset {
                    None => sink.tag(0),
                    Some(value) => {
                        sink.tag(1);
                        value.write_preimage(sink);
                    }
                }
            }
        }
    }
}
