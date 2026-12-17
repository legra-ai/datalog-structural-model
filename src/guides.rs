//! Doctest coverage for the Rust examples in the `docs/` guides.

#[doc = include_str!("../docs/aggregates.md")]
mod aggregates {}

#[doc = include_str!("../docs/expressions.md")]
mod expressions {}

#[doc = include_str!("../docs/getting-started.md")]
mod getting_started {}

#[doc = include_str!("../docs/negation.md")]
mod negation {}

#[doc = include_str!("../docs/rule-heads.md")]
mod rule_heads {}

#[doc = include_str!("../docs/serialization.md")]
mod serialization {}

#[doc = include_str!("../docs/termination.md")]
mod termination {}

#[doc = include_str!("../docs/validation.md")]
mod validation {}
