---
title: Overview
nav_order: 0
permalink: /overview/
---
# Datalog structural model

Typed Datalog rule programs, validation, and stratification analysis.

`datalog-structural-model` is the finite rule-program layer between a rule authoring or
compiler front-end and an evaluator. It models predicates, variables, terms,
atoms, rules, filters, bindings, and aggregates, then validates safety and
computes rule strata over complete tuple patterns for programs with negation.

It does not read input data, execute rules, retain a fact store, or collect
solutions. Evaluation engines can consume a validated `Program` while keeping
facts and derived results in their own asynchronous, backpressured, and
spill-capable data paths.

- [Getting started](getting-started.md): build and validate a first rule program.
- [Rule heads](rule-heads.md): atomic, conjunctive, existential, disjunctive and inconsistency heads.
- [Validation and stratification](validation.md): safety, strata, error locations and codes, validation limits.
- [Negation](negation.md): negated atoms and range-restricted negated conjunctions.
- [Termination](termination.md): weak-acyclicity analysis and its certificates.
- [Profiles and capabilities](capabilities.md): language profiles and exact capability requirements.
- [Aggregates](aggregates.md): multiplicity, typed computations, grouping contracts and shared groups.
- [Binding and filter expressions](expressions.md): triple terms, ordered, Boolean and conditional expressions, term identity, literal metadata.
- [Scalar functions and datatypes](scalar-functions.md): arithmetic, mathematics, casts, temporal values, IRIs and value generators.
- [Semantic similarity](semantic-similarity.md): string similarity scores evaluated outside the model.
- [Serialization and identity](serialization.md): Serde transport, checked loading and canonical digests.
- [Rule features compared with RDFox](rdfox-coverage.md): which features of RDFox rules the IR can hold, by group.
- [Rust API reference](https://docs.rs/datalog-structural-model): generated from the published crate.

Source and issue tracking: [GitHub](https://github.com/legra-ai/datalog-structural-model). Package: [crates.io](https://crates.io/crates/datalog-structural-model). License: MIT OR Apache-2.0.
