//! Datalog intermediate representation.

mod aggregate;
mod aggregate_computation;
mod aggregate_contract;
mod atom;
mod bind;
mod discard;
mod equality_mode;
mod error;
mod filter;
mod geographic;
mod ground;
mod head;
mod keyed_aggregate;
mod kind_names;
mod literal;
mod program;
mod rule;
mod serde_input;
mod structural_term;
mod symbol_serde;
mod symbols;
mod temporal;
mod term;
mod term_shape;
mod timezone;
mod triple_function;
pub(crate) mod walk;

#[cfg(test)]
mod tests;

pub use aggregate::{
    AggregateBinding, AggregateBody, AggregateFunction, AggregateMultiplicity, Aggregator,
};
pub use aggregate_computation::AggregateComputation;
pub use atom::Atom;
pub use bind::BindExpr;
pub use equality_mode::EqualityMode;
pub use error::ProgramValidationError;
pub use filter::BuiltinFilter;
pub use geographic::GeographicDistance;
pub use ground::{GroundAtom, GroundTerm};
pub use head::{
    EmptyHeadCollection, ExistentialVariables, HeadCollectionKind, HeadConjunction,
    HeadDisjunction, HeadForm, RuleHead,
};
pub use keyed_aggregate::{KeyedAggregateFunction, KeyedAggregator};
pub use literal::Literal;
pub use program::Program;
pub use rule::Rule;
pub use symbols::{ConstantSymbol, PredicateSymbol, VariableSymbol};
pub use temporal::TemporalConstructor;
pub use term::Term;
pub use timezone::TimezoneAdjustment;
pub use triple_function::TripleTermFunction;

pub use structural_term::TermShapeError;

pub use aggregate_contract::{
    AggregateContractError, AggregateGrouping, AggregateMode, CountTuple, EmptyGroupPolicy,
    GroupKeys, Percentile, PercentileAggregator, PercentileFunction,
};
