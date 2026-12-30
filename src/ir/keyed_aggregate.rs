//! Exact extrema-key and ordered payload selection over paired inputs.
use super::AggregateMultiplicity;
/// Paired value/key aggregate function, independent of multiplicity.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[non_exhaustive]
pub enum KeyedAggregateFunction {
    /// Minimum value among rows with the minimum key.
    MinArgMin,
    /// Maximum value among rows with the minimum key.
    MaxArgMin,
    /// Minimum value among rows with the maximum key.
    MinArgMax,
    /// Maximum value among rows with the maximum key.
    MaxArgMax,
    /// First defined payload at the minimum key in processing order.
    SampleArgMin,
    /// First defined payload at the maximum key in processing order.
    SampleArgMax,
}
/// An exact paired aggregate operation. Processing mode controls sampling order.
/// The evaluator owns value/key ordering,
/// tie equality, undefined operands and result encoding. Distinctness applies
/// to evaluated (value, key) pairs under the evaluator's input identity.
/// This vocabulary provides no evaluator implementation.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[non_exhaustive]
pub enum KeyedAggregator {
    /// Minimum value among rows with the minimum key. Input multiplicity: all.
    MinArgMinAll,
    /// Minimum value among rows with the minimum key. Input multiplicity: distinct.
    MinArgMinDistinct,
    /// Maximum value among rows with the minimum key. Input multiplicity: all.
    MaxArgMinAll,
    /// Maximum value among rows with the minimum key. Input multiplicity: distinct.
    MaxArgMinDistinct,
    /// Minimum value among rows with the maximum key. Input multiplicity: all.
    MinArgMaxAll,
    /// Minimum value among rows with the maximum key. Input multiplicity: distinct.
    MinArgMaxDistinct,
    /// Maximum value among rows with the maximum key. Input multiplicity: all.
    MaxArgMaxAll,
    /// Maximum value among rows with the maximum key. Input multiplicity: distinct.
    MaxArgMaxDistinct,
    /// Ordered payload sampling with exact key selection and multiplicity.
    SampleArgMinAll,
    /// Ordered payload sampling with exact key selection and multiplicity.
    SampleArgMinDistinct,
    /// Ordered payload sampling with exact key selection and multiplicity.
    SampleArgMaxAll,
    /// Ordered payload sampling with exact key selection and multiplicity.
    SampleArgMaxDistinct,
}
impl KeyedAggregator {
    /// Every exact paired operation in declaration order.
    pub const ALL: &'static [Self] = &[
        Self::MinArgMinAll,
        Self::MinArgMinDistinct,
        Self::MaxArgMinAll,
        Self::MaxArgMinDistinct,
        Self::MinArgMaxAll,
        Self::MinArgMaxDistinct,
        Self::MaxArgMaxAll,
        Self::MaxArgMaxDistinct,
        Self::SampleArgMinAll,
        Self::SampleArgMinDistinct,
        Self::SampleArgMaxAll,
        Self::SampleArgMaxDistinct,
    ];
    /// Select the exact function and multiplicity.
    #[must_use]
    pub const fn new(
        function: KeyedAggregateFunction,
        multiplicity: AggregateMultiplicity,
    ) -> Self {
        match (function, multiplicity) {
            (KeyedAggregateFunction::SampleArgMin, AggregateMultiplicity::All) => {
                Self::SampleArgMinAll
            }
            (KeyedAggregateFunction::SampleArgMin, AggregateMultiplicity::Distinct) => {
                Self::SampleArgMinDistinct
            }
            (KeyedAggregateFunction::SampleArgMax, AggregateMultiplicity::All) => {
                Self::SampleArgMaxAll
            }
            (KeyedAggregateFunction::SampleArgMax, AggregateMultiplicity::Distinct) => {
                Self::SampleArgMaxDistinct
            }
            (KeyedAggregateFunction::MinArgMin, AggregateMultiplicity::All) => Self::MinArgMinAll,
            (KeyedAggregateFunction::MinArgMin, AggregateMultiplicity::Distinct) => {
                Self::MinArgMinDistinct
            }
            (KeyedAggregateFunction::MaxArgMin, AggregateMultiplicity::All) => Self::MaxArgMinAll,
            (KeyedAggregateFunction::MaxArgMin, AggregateMultiplicity::Distinct) => {
                Self::MaxArgMinDistinct
            }
            (KeyedAggregateFunction::MinArgMax, AggregateMultiplicity::All) => Self::MinArgMaxAll,
            (KeyedAggregateFunction::MinArgMax, AggregateMultiplicity::Distinct) => {
                Self::MinArgMaxDistinct
            }
            (KeyedAggregateFunction::MaxArgMax, AggregateMultiplicity::All) => Self::MaxArgMaxAll,
            (KeyedAggregateFunction::MaxArgMax, AggregateMultiplicity::Distinct) => {
                Self::MaxArgMaxDistinct
            }
        }
    }
    /// The paired function.
    #[must_use]
    pub const fn function(self) -> KeyedAggregateFunction {
        match self {
            Self::SampleArgMinAll | Self::SampleArgMinDistinct => {
                KeyedAggregateFunction::SampleArgMin
            }
            Self::SampleArgMaxAll | Self::SampleArgMaxDistinct => {
                KeyedAggregateFunction::SampleArgMax
            }
            Self::MinArgMinAll | Self::MinArgMinDistinct => KeyedAggregateFunction::MinArgMin,
            Self::MaxArgMinAll | Self::MaxArgMinDistinct => KeyedAggregateFunction::MaxArgMin,
            Self::MinArgMaxAll | Self::MinArgMaxDistinct => KeyedAggregateFunction::MinArgMax,
            Self::MaxArgMaxAll | Self::MaxArgMaxDistinct => KeyedAggregateFunction::MaxArgMax,
        }
    }
    /// The authored input multiplicity.
    #[must_use]
    pub const fn multiplicity(self) -> AggregateMultiplicity {
        match self {
            Self::SampleArgMinAll | Self::SampleArgMaxAll => AggregateMultiplicity::All,
            Self::SampleArgMinDistinct | Self::SampleArgMaxDistinct => {
                AggregateMultiplicity::Distinct
            }
            Self::MinArgMinAll | Self::MaxArgMinAll | Self::MinArgMaxAll | Self::MaxArgMaxAll => {
                AggregateMultiplicity::All
            }
            Self::MinArgMinDistinct
            | Self::MaxArgMinDistinct
            | Self::MinArgMaxDistinct
            | Self::MaxArgMaxDistinct => AggregateMultiplicity::Distinct,
        }
    }
    /// Stable diagnostic operation name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::SampleArgMinAll => "SAMPLE_ARGMIN",
            Self::SampleArgMinDistinct => "SAMPLE_ARGMIN DISTINCT",
            Self::SampleArgMaxAll => "SAMPLE_ARGMAX",
            Self::SampleArgMaxDistinct => "SAMPLE_ARGMAX DISTINCT",
            Self::MinArgMinAll => "MIN_ARGMIN",
            Self::MinArgMinDistinct => "MIN_ARGMIN DISTINCT",
            Self::MaxArgMinAll => "MAX_ARGMIN",
            Self::MaxArgMinDistinct => "MAX_ARGMIN DISTINCT",
            Self::MinArgMaxAll => "MIN_ARGMAX",
            Self::MinArgMaxDistinct => "MIN_ARGMAX DISTINCT",
            Self::MaxArgMaxAll => "MAX_ARGMAX",
            Self::MaxArgMaxDistinct => "MAX_ARGMAX DISTINCT",
        }
    }
}
