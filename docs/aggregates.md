---
title: Aggregates
permalink: /aggregates/
nav_order: 7
---
# Aggregates

## Aggregate multiplicity

Aggregate operations explicitly select whether to retain repeated input values:
`CountAll` counts every value, while `CountDistinct` counts unique values.
`SumAll`, `MinAll`, `MaxAll`, `AvgAll`, and `ProductAll` have corresponding
`Distinct` variants. `AggregateMultiplicity::All` retains one input value per matching
inner binding; `Distinct` removes duplicate input values before folding.
This does not add duplicate facts to a Datalog relation.

```rust
use datalog_structural_model::{AggregateFunction, AggregateMultiplicity, Aggregator};
let count = Aggregator::new(AggregateFunction::Count, AggregateMultiplicity::All);
assert_eq!(count, Aggregator::CountAll);
assert_eq!(count.multiplicity(), AggregateMultiplicity::All);
```

`DatalogFeature::Aggregate` selects an exact operation: declaring `SumAll` and
`CountDistinct` does not admit `SumDistinct` or `CountAll`. A profile advertises
only operations its evaluator implements. This crate models and validates the
operations; it does not execute a fold.

`AggregateFunction::Product` selects numeric product. Its exact operations are
`ProductAll` and `ProductDistinct`, with diagnostic names `PRODUCT` and
`PRODUCT DISTINCT`. Evaluators own the numeric domain, promotion, distinct-value
identity, arithmetic ordering, and undefined-result handling. These operation
identities make no claim about an evaluator's support or an empty-group result.
New exhaustive enum variants require explicit consumer handling; a capability
for an existing aggregate does not imply product support.

`AggregateFunction::CountMin` and `CountMax` select counts of input values equal
to the group's minimum or maximum. Their exact operations are `CountMinAll`,
`CountMinDistinct`, `CountMaxAll`, and `CountMaxDistinct`. For repeated numeric
inputs `[1, 1, 2]`, counting minimum occurrences retains both copies in the
`All` mode and one in the `Distinct` mode. Declaring ordinary count, minimum,
or maximum capabilities does not admit these operations. Evaluators own the
comparison, distinct-value identity, and undefined-input rules, as for the
existing extrema operations. The model does not evaluate these counts or
establish empty-group behavior. Exact operator tags remain unchanged; exhaustive
aggregate matches must handle the appended variants.

## Typed aggregate computations

`AggregateBinding::computation` records each result computation within its
shared `AggregateBody` grouping scope.
`AggregateComputation::Fold` owns an exact unary operation and one `BindExpr`.
`AggregateComputation::Keyed` owns an exact paired operation, a value expression
and a key expression. Both operands are evaluated within the inner scope and
remain inside the aggregate: hoisting a fallible payload into `BIND` can remove
a row before key selection and change the result.

`KeyedAggregateFunction` selects `MinArgMin`, `MaxArgMin`, `MinArgMax` or
`MaxArgMax`; `KeyedAggregator` records each function with `All` or `Distinct`
input multiplicity. Key selection happens first; value selection considers its
ties. Distinctness applies to evaluated value/key pairs under the evaluator's
identity contract. The evaluator owns ordering, undefined results and encoding.
Declaring ordinary minima, maxima or their counts does not admit paired
selection: it requires the exact `DatalogFeature::KeyedAggregate` capability.
Every nested operand operation also requires its own capability.

```rust
use datalog_structural_model::{
    AggregateComputation, BindExpr, KeyedAggregator, Term, VariableSymbol,
};
let select = AggregateComputation::Keyed {
    aggregator: KeyedAggregator::MinArgMaxAll,
    value: BindExpr::Term(Term::Variable(VariableSymbol::new("name"))),
    key: BindExpr::Term(Term::Variable(VariableSymbol::new("score"))),
};
assert_eq!(select.variables().len(), 2);
```

Operand variables must be bound within the aggregate. Group keys and result
freshness retain their scope rules. Validation, checked JSON/Postcard decoding,
feature discovery, structural limits and conservative clock analysis inspect
all operands. Aggregation remains unavailable in `SameAs` mode. Scalar-fold
source analysis agrees with an explicit inner binding; paired analysis retains
both operand origins. These checks use the current conservative argument-position graph,
without claiming that their runtime computations are equivalent.

This is a breaking source/transport shape change: update aggregate constructors
and serialized documents; there is no compatibility reader. The changed
canonical encoding uses `program-digest/v4`, with separate unary/paired
computation identities. All program digests and derived contract digests change.
Ground-term identities, nonaggregate transport bytes and exact unary operator
tags retain their meanings. This model defines representation and validation, not execution of
folds or paired selection. Row and tuple counts, processing modes and grouping policies are explicit
computation contracts. Multiple result bindings retain the same authored group context.

## Sampling and string concatenation

`Aggregator::SampleAll` and `SampleDistinct` select the first defined input in
the result's processing order. `KeyedAggregator::SampleArgMinAll`,
`SampleArgMinDistinct`, `SampleArgMaxAll` and `SampleArgMaxDistinct` first select
the key extremum, then sample a defined payload among its ties. Payloads remain
inside that selection context; a fallible payload must not discard a row before
the key extremum is established. Each operation requires its own exact aggregate
capability. These represent [SAMPLE](https://www.w3.org/TR/sparql11-query/#defn_aggSample)
selection without defining an evaluator's value ordering or result encoding.
No defined input yields an undefined sample; the grouping policy separately
controls whether an empty global group exists.

`AggregateComputation::GroupConcat { multiplicity, input, separator }` models
[GROUP_CONCAT](https://www.w3.org/TR/sparql11-query/#defn_aggGroupConcat).
Its separator is mandatory authored UTF-8 text; an empty separator is valid.
The source adapter must explicitly provide any source-language default, such as
a space. Exact text bytes, input multiplicity and the existing per-result
`AggregateMode` all participate in structural identity. Admission requires
`DatalogFeature::GroupConcat(multiplicity)` and each nested input capability.

`Stable` requires repeatable processing under the selected evaluator's ordering
contract; `Relaxed` retains producer order and may change order-sensitive results.
Evaluators own definedness, string admission, distinct-value identity and result
encoding. The model retains finite authored expressions and separator parameters,
never runtime groups or generated strings.

Exhaustive matches on `AggregateFunction`, `Aggregator`, `KeyedAggregateFunction`,
`KeyedAggregator`, `AggregateComputation` and `DatalogFeature` must handle the new
variants. Existing variants retain their transport tags and digest preimages.
This extension neither enables evaluator support nor changes conservative
termination analysis.

## Explicit aggregate contracts

Every `AggregateBody` selects one `grouping` and an ordered `bindings` list.
Each `AggregateBinding` selects its own `mode`. `Stable` requests a
repeatable input order under the evaluator's ordering contract; `Relaxed` uses
producer order. Providers may stream or spill. The model neither stores groups
nor selects a sorting or numeric algorithm.

`AggregateGrouping::Global` explicitly selects `EmptyGroupPolicy::Omit` or
`Emit`. Emit computes once over an empty global group; the function owns its
empty-input result. `AggregateGrouping::Keys` requires nonempty `GroupKeys` and
produces only observed key groups. The borrowed `group_by()` getter exposes
those keys. Source adapters resolve their language's defaults before construction.
Missing fields and the former `group_by` field are rejected.

Ordinary folds include population/sample standard deviation (`StdDevPop` and
`StdDevSamp`), population/sample variance (`VarPop` and `VarSamp`), and the modal
value (`Mode`), each with All/Distinct multiplicity. Mode chooses the minimum
value under the evaluator's ordering when frequencies tie. Numeric domains,
precision, undefined values and insufficient-input results belong to the evaluator.

`AggregateComputation::Percentile` carries a Continuous/Discrete exact operation,
a scalar input, and a checked `Percentile`. Its canonical decimal is `0`, `1`,
or `0.fraction` ending in a nonzero digit. Arbitrary authored precision is retained;
JSON numbers and noncanonical spellings are rejected. This is a value descriptor,
not an XSD lexical parser. Interpolation and discrete-rank conventions belong to
the selected evaluator.

`CountRows` counts complete logical inner bindings. `CountTuple` counts evaluated
expression tuples with at least two operands; scalar count remains a Fold.
Distinctness applies to complete bindings or complete evaluated tuples,
respectively. Tuple operands remain in their aggregate context; the evaluator
owns their definedness and must not turn a component into an earlier body filter.

Every aggregate context, even one with no result bindings, requires the
`AggregateGroups` capability. Profiles also require exact per-binding
processing-mode, function, percentile and count-arity
capabilities. Emitting an empty global group requires `EmptyGlobalGroup` support.
Constructors and JSON/Postcard decoding enforce nonempty keys, tuple arity and
exact percentile parameters. Aggregation remains stratified and unavailable under
SameAs equality. These descriptors provide no aggregate execution or consumer
support claim.

The ordered result-binding sequence and grouping metadata use
`program-digest/v4`. Recompute all program identities and derived contract
identities. Ground identities and existing exact operation tags remain unchanged.

## Shared aggregate groups

`AggregateBody` contains `bindings: Vec<AggregateBinding>`, `grouping` and one
shared `inner_body`. Each binding owns `result_var`, `computation` and `mode`.
All bindings read the inner scope independently; a result from one binding does
not become an input to another. Targets are distinct and fresh against outer
bindings, prior aggregate exports and grouping keys. Only keys and targets leave
the inner scope.

An empty bindings list projects the observed grouping keys without computing a
dummy count. A global group projects an empty tuple; `Omit` and `Emit` still
select whether an empty global input produces a group. With results present,
`Emit` evaluates every binding over that empty group under its value contract.
Modes belong to individual bindings, so one group may request both Stable and
Relaxed results while retaining one shared row context. Providers own execution,
ordering, numeric behavior and undefined-result handling.

The former body-level `result_var`, `computation` and `mode` fields are rejected;
there is one representation for zero, one or many results. Canonical program
identities use `program-digest/v4`: the ordered binding sequence (each target,
computation and mode), then grouping and the shared inner body. Recompute program
and derived validation-contract identities. Historical golden fixtures remain
frozen; new fixtures record the v4 encoding. No runtime support is implied.
