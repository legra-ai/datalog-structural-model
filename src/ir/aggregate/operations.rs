//! Exact fold operations and input multiplicity.
/// Input multiplicity of an aggregate operation.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[non_exhaustive]
pub enum AggregateMultiplicity {
    /// Retain each input value for every matching inner binding.
    All,
    /// Eliminate duplicate input values before folding the group.
    Distinct,
}

/// The aggregate function, independent of input multiplicity.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[non_exhaustive]
pub enum AggregateFunction {
    /// Number of input values.
    Count,
    /// Numeric sum of input values.
    Sum,
    /// Minimum input value.
    Min,
    /// Maximum input value.
    Max,
    /// Arithmetic mean of input values.
    Avg,
    /// Numeric product of input values.
    Product,
    /// Number of inputs equal to the minimum input value.
    CountMin,
    /// Number of inputs equal to the maximum input value.
    CountMax,
    /// The StdDevPop statistical function.
    StdDevPop,
    /// The StdDevSamp statistical function.
    StdDevSamp,
    /// The VarPop statistical function.
    VarPop,
    /// The VarSamp statistical function.
    VarSamp,
    /// The Mode statistical function.
    Mode,
    /// Select the first defined input in the result's processing order.
    Sample,
}

/// An exact aggregate operation, including input multiplicity.
///
/// The first five variants retain the Postcard tags and canonical digest
/// meanings of the original vocabulary. JSON names are explicit; unqualified
/// legacy names are rejected. This vocabulary declares no evaluator support.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub enum Aggregator {
    /// Count distinct input values.
    CountDistinct,
    /// Sum all input values, retaining duplicates.
    SumAll,
    /// Minimum over all input values.
    MinAll,
    /// Maximum over all input values.
    MaxAll,
    /// Arithmetic mean over all input values.
    AvgAll,
    /// Count every input value, retaining duplicates.
    CountAll,
    /// Sum distinct input values.
    SumDistinct,
    /// Minimum over distinct input values.
    MinDistinct,
    /// Maximum over distinct input values.
    MaxDistinct,
    /// Arithmetic mean over distinct input values.
    AvgDistinct,
    /// Numeric product of all input values, retaining duplicates.
    /// Numeric types and undefined-result handling belong to the evaluator.
    ProductAll,
    /// Numeric product after eliminating duplicate input values.
    /// Distinctness follows the evaluator's input-value identity contract.
    ProductDistinct,
    /// Count all inputs equal to the minimum under the evaluator's ordering.
    CountMinAll,
    /// Count distinct inputs equal to the minimum under the evaluator's ordering.
    CountMinDistinct,
    /// Count all inputs equal to the maximum under the evaluator's ordering.
    CountMaxAll,
    /// Count distinct inputs equal to the maximum under the evaluator's ordering.
    CountMaxDistinct,
    /// StdDevPop with all input values.
    StdDevPopAll,
    /// StdDevPop with distinct input values.
    StdDevPopDistinct,
    /// StdDevSamp with all input values.
    StdDevSampAll,
    /// StdDevSamp with distinct input values.
    StdDevSampDistinct,
    /// VarPop with all input values.
    VarPopAll,
    /// VarPop with distinct input values.
    VarPopDistinct,
    /// VarSamp with all input values.
    VarSampAll,
    /// VarSamp with distinct input values.
    VarSampDistinct,
    /// Mode with all input values.
    ModeAll,
    /// Mode with distinct input values.
    ModeDistinct,
    /// First defined input in processing order, retaining duplicates.
    SampleAll,
    /// First defined input in processing order after distinct-value selection.
    SampleDistinct,
}

impl Aggregator {
    /// Every exact operation, in declaration order.
    pub const ALL: &'static [Self] = &[
        Self::CountDistinct,
        Self::SumAll,
        Self::MinAll,
        Self::MaxAll,
        Self::AvgAll,
        Self::CountAll,
        Self::SumDistinct,
        Self::MinDistinct,
        Self::MaxDistinct,
        Self::AvgDistinct,
        Self::ProductAll,
        Self::ProductDistinct,
        Self::CountMinAll,
        Self::CountMinDistinct,
        Self::CountMaxAll,
        Self::CountMaxDistinct,
        Self::StdDevPopAll,
        Self::StdDevPopDistinct,
        Self::StdDevSampAll,
        Self::StdDevSampDistinct,
        Self::VarPopAll,
        Self::VarPopDistinct,
        Self::VarSampAll,
        Self::VarSampDistinct,
        Self::ModeAll,
        Self::ModeDistinct,
        Self::SampleAll,
        Self::SampleDistinct,
    ];

    /// Select an exact function and multiplicity combination.
    #[must_use]
    pub const fn new(function: AggregateFunction, multiplicity: AggregateMultiplicity) -> Self {
        match (function, multiplicity) {
            (AggregateFunction::Count, AggregateMultiplicity::All) => Self::CountAll,
            (AggregateFunction::Count, AggregateMultiplicity::Distinct) => Self::CountDistinct,
            (AggregateFunction::Sum, AggregateMultiplicity::All) => Self::SumAll,
            (AggregateFunction::Sum, AggregateMultiplicity::Distinct) => Self::SumDistinct,
            (AggregateFunction::Min, AggregateMultiplicity::All) => Self::MinAll,
            (AggregateFunction::Min, AggregateMultiplicity::Distinct) => Self::MinDistinct,
            (AggregateFunction::Max, AggregateMultiplicity::All) => Self::MaxAll,
            (AggregateFunction::Max, AggregateMultiplicity::Distinct) => Self::MaxDistinct,
            (AggregateFunction::Avg, AggregateMultiplicity::All) => Self::AvgAll,
            (AggregateFunction::Avg, AggregateMultiplicity::Distinct) => Self::AvgDistinct,
            (AggregateFunction::Product, AggregateMultiplicity::All) => Self::ProductAll,
            (AggregateFunction::Product, AggregateMultiplicity::Distinct) => Self::ProductDistinct,
            (AggregateFunction::CountMin, AggregateMultiplicity::All) => Self::CountMinAll,
            (AggregateFunction::CountMin, AggregateMultiplicity::Distinct) => {
                Self::CountMinDistinct
            }
            (AggregateFunction::CountMax, AggregateMultiplicity::All) => Self::CountMaxAll,
            (AggregateFunction::CountMax, AggregateMultiplicity::Distinct) => {
                Self::CountMaxDistinct
            }
            (AggregateFunction::StdDevPop, AggregateMultiplicity::All) => Self::StdDevPopAll,
            (AggregateFunction::StdDevPop, AggregateMultiplicity::Distinct) => {
                Self::StdDevPopDistinct
            }
            (AggregateFunction::StdDevSamp, AggregateMultiplicity::All) => Self::StdDevSampAll,
            (AggregateFunction::StdDevSamp, AggregateMultiplicity::Distinct) => {
                Self::StdDevSampDistinct
            }
            (AggregateFunction::VarPop, AggregateMultiplicity::All) => Self::VarPopAll,
            (AggregateFunction::VarPop, AggregateMultiplicity::Distinct) => Self::VarPopDistinct,
            (AggregateFunction::VarSamp, AggregateMultiplicity::All) => Self::VarSampAll,
            (AggregateFunction::VarSamp, AggregateMultiplicity::Distinct) => Self::VarSampDistinct,
            (AggregateFunction::Mode, AggregateMultiplicity::All) => Self::ModeAll,
            (AggregateFunction::Mode, AggregateMultiplicity::Distinct) => Self::ModeDistinct,
            (AggregateFunction::Sample, AggregateMultiplicity::All) => Self::SampleAll,
            (AggregateFunction::Sample, AggregateMultiplicity::Distinct) => Self::SampleDistinct,
        }
    }

    /// The function selected by this operation.
    #[must_use]
    pub const fn function(self) -> AggregateFunction {
        match self {
            Self::CountAll | Self::CountDistinct => AggregateFunction::Count,
            Self::SumAll | Self::SumDistinct => AggregateFunction::Sum,
            Self::MinAll | Self::MinDistinct => AggregateFunction::Min,
            Self::MaxAll | Self::MaxDistinct => AggregateFunction::Max,
            Self::AvgAll | Self::AvgDistinct => AggregateFunction::Avg,
            Self::ProductAll | Self::ProductDistinct => AggregateFunction::Product,
            Self::CountMinAll | Self::CountMinDistinct => AggregateFunction::CountMin,
            Self::CountMaxAll | Self::CountMaxDistinct => AggregateFunction::CountMax,
            Self::StdDevPopAll | Self::StdDevPopDistinct => AggregateFunction::StdDevPop,
            Self::StdDevSampAll | Self::StdDevSampDistinct => AggregateFunction::StdDevSamp,
            Self::VarPopAll | Self::VarPopDistinct => AggregateFunction::VarPop,
            Self::VarSampAll | Self::VarSampDistinct => AggregateFunction::VarSamp,
            Self::ModeAll | Self::ModeDistinct => AggregateFunction::Mode,
            Self::SampleAll | Self::SampleDistinct => AggregateFunction::Sample,
        }
    }

    /// Whether this operation retains or eliminates duplicate input values.
    #[must_use]
    pub const fn multiplicity(self) -> AggregateMultiplicity {
        match self {
            Self::CountAll
            | Self::SumAll
            | Self::MinAll
            | Self::MaxAll
            | Self::AvgAll
            | Self::ProductAll
            | Self::CountMinAll
            | Self::CountMaxAll
            | Self::StdDevPopAll
            | Self::StdDevSampAll
            | Self::VarPopAll
            | Self::VarSampAll
            | Self::ModeAll
            | Self::SampleAll => AggregateMultiplicity::All,
            Self::CountDistinct
            | Self::SumDistinct
            | Self::MinDistinct
            | Self::MaxDistinct
            | Self::AvgDistinct
            | Self::ProductDistinct
            | Self::CountMinDistinct
            | Self::CountMaxDistinct
            | Self::StdDevPopDistinct
            | Self::StdDevSampDistinct
            | Self::VarPopDistinct
            | Self::VarSampDistinct
            | Self::ModeDistinct
            | Self::SampleDistinct => AggregateMultiplicity::Distinct,
        }
    }

    /// Canonical uppercase diagnostic name, including a DISTINCT qualifier.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CountAll => "COUNT",
            Self::CountDistinct => "COUNT DISTINCT",
            Self::SumAll => "SUM",
            Self::SumDistinct => "SUM DISTINCT",
            Self::MinAll => "MIN",
            Self::MinDistinct => "MIN DISTINCT",
            Self::MaxAll => "MAX",
            Self::MaxDistinct => "MAX DISTINCT",
            Self::AvgAll => "AVG",
            Self::AvgDistinct => "AVG DISTINCT",
            Self::ProductAll => "PRODUCT",
            Self::ProductDistinct => "PRODUCT DISTINCT",
            Self::CountMinAll => "COUNT_MIN",
            Self::CountMinDistinct => "COUNT_MIN DISTINCT",
            Self::CountMaxAll => "COUNT_MAX",
            Self::CountMaxDistinct => "COUNT_MAX DISTINCT",
            Self::StdDevPopAll => "STDDEV_POP",
            Self::StdDevPopDistinct => "STDDEV_POP DISTINCT",
            Self::StdDevSampAll => "STDDEV_SAMP",
            Self::StdDevSampDistinct => "STDDEV_SAMP DISTINCT",
            Self::VarPopAll => "VAR_POP",
            Self::VarPopDistinct => "VAR_POP DISTINCT",
            Self::VarSampAll => "VAR_SAMP",
            Self::VarSampDistinct => "VAR_SAMP DISTINCT",
            Self::ModeAll => "MODE",
            Self::ModeDistinct => "MODE DISTINCT",
            Self::SampleAll => "SAMPLE",
            Self::SampleDistinct => "SAMPLE DISTINCT",
        }
    }
}
