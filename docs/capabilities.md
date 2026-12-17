---
title: Profiles and capabilities
permalink: /capabilities/
nav_order: 6
---
# Profiles and capabilities

## Explicit Datalog language profiles

`DatalogProfile::positive()` describes positive flat Datalog without extension
operators. `DatalogProfile::stratified()` adds stratified negation. Custom profiles
pair an explicit `DatalogCapabilities` set with an equality validation regime.

`Program::required_capabilities()` inspects the entire program, including nested
bindings, filters, triple terms, Skolem terms, aggregate inner bodies and head
forms. Filter,
binding and aggregate requirements identify exact operations, rather than broad
"supports expressions" flags. `Program::validate_for` rejects unsupported
features with a typed missing-capability set, and retains the existing rejection
of negation/aggregation under equality rewriting.

Non-atomic heads need `ConjunctiveHeads`, `ExistentialHeads`,
`DisjunctiveHeads` or `InconsistencyConstraints`. `Program::validate_for`
checks head forms first and refuses the first rule whose form is not declared
with `ProfileCheckError::UnsupportedHeadForm { rule, form }` (code
`unsupported-head-form`), never folded into the generic missing-capability
error.

A capability declaration describes a contract, not proof of engine support.
`DatalogCapabilities::all_model_features()` lists what the IR can represent;
an engine must independently declare and test what it implements. Forward and
backward execution remain separate from the language profile.

RDFS, OWL 2 RL/RDF, Horst and vendor-compatible entailment presets belong in
RDF reasoning rule packages. They can consume this model without adding OWL or
backend dependencies to the generic Datalog layer. This crate does not yet
provide those RDF rules or enable new inference modes in Python packages.
