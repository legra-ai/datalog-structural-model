//! Aggregation IR declarations; execution belongs to the selected evaluator.
//! Every inner predicate dependency is strict, so recursive aggregation is
//! rejected by stratification. Grouping, processing order and scalar parameters
//! are explicit; the model does not store groups or execute folds.
mod binding;
mod body;
pub use binding::AggregateBinding;
mod operations;
pub use body::AggregateBody;
pub use operations::{AggregateFunction, AggregateMultiplicity, Aggregator};
