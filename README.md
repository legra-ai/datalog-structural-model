# datalog-structural-model

[![Crates.io](https://img.shields.io/crates/v/datalog-structural-model.svg?cacheSeconds=300)](https://crates.io/crates/datalog-structural-model)
[![Documentation](https://docs.rs/datalog-structural-model/badge.svg?cacheSeconds=300)](https://docs.rs/datalog-structural-model)
[![CI](https://github.com/legra-ai/datalog-structural-model/actions/workflows/ci.yml/badge.svg?branch=main&cacheSeconds=300)](https://github.com/legra-ai/datalog-structural-model/actions/workflows/ci.yml)
[![Downloads](https://img.shields.io/crates/d/datalog-structural-model.svg?cacheSeconds=300)](https://crates.io/crates/datalog-structural-model)
[![License](https://img.shields.io/crates/l/datalog-structural-model.svg?cacheSeconds=300)](LICENSE-APACHE)

Typed Datalog rule programs, validation, and stratification analysis.

`datalog-structural-model` is the finite rule-program layer between a rule authoring or
compiler front-end and an evaluator. It models predicates, variables, terms,
atoms, rules, filters, bindings, and aggregates, then validates safety and
computes rule strata over complete tuple patterns for programs with negation.

It does not read input data, execute rules, retain a fact store, or collect
solutions. Evaluation engines can consume a validated `Program` while keeping
facts and derived results in their own asynchronous, backpressured, and
spill-capable data paths.

[Guides](https://legra-ai.github.io/datalog-structural-model/)
· [Getting started](https://legra-ai.github.io/datalog-structural-model/getting-started/)
· [Rust API reference](https://docs.rs/datalog-structural-model)

## Guides

- [Getting started](https://legra-ai.github.io/datalog-structural-model/getting-started/): build and validate a first rule program.
- [Rule heads](https://legra-ai.github.io/datalog-structural-model/rule-heads/): atomic, conjunctive, existential, disjunctive and inconsistency heads.
- [Validation and stratification](https://legra-ai.github.io/datalog-structural-model/validation/): safety, strata, error locations and codes, validation limits.
- [Negation](https://legra-ai.github.io/datalog-structural-model/negation/): negated atoms and range-restricted negated conjunctions.
- [Termination](https://legra-ai.github.io/datalog-structural-model/termination/): weak-acyclicity analysis and its certificates.
- [Profiles and capabilities](https://legra-ai.github.io/datalog-structural-model/capabilities/): language profiles and exact capability requirements.
- [Aggregates](https://legra-ai.github.io/datalog-structural-model/aggregates/): multiplicity, typed computations, grouping contracts and shared groups.
- [Binding and filter expressions](https://legra-ai.github.io/datalog-structural-model/expressions/): triple terms, ordered, Boolean and conditional expressions, term identity, literal metadata.
- [Scalar functions and datatypes](https://legra-ai.github.io/datalog-structural-model/scalar-functions/): arithmetic, mathematics, casts, temporal values, IRIs and value generators.
- [Semantic similarity](https://legra-ai.github.io/datalog-structural-model/semantic-similarity/): string similarity scores evaluated outside the model.
- [Serialization and identity](https://legra-ai.github.io/datalog-structural-model/serialization/): Serde transport, checked loading and canonical digests.
- [Rule features compared with RDFox](https://legra-ai.github.io/datalog-structural-model/rdfox-coverage/): which features of RDFox rules the IR can hold, by group.

## Scope

This crate contains rule-program data structures and pure validation only. It
does not provide a parser or CST for a Datalog source language, and it does not
define an execution runtime. Those are separate layers so that parsers can
stream source tokens and evaluators can stream facts and results without
turning this IR crate into an in-memory data engine.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.
