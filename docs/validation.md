---
title: Validation and stratification
permalink: /validation/
nav_order: 3
---
# Validation and stratification

`Program::validate` checks range restriction, variable safety, supported
expression structure, and the absence of cycles through negation. A valid
program can be passed to a forward or backward evaluator. `Program::stratify`
exposes the calculated strata when an evaluator needs to schedule them.

The dependency graph uses strongly connected components and preserves the
distinction between positive and negative dependencies. A recursive positive
cycle is valid; a cycle that contains a negated dependency is rejected.

## Error locations and codes

Every validation error that concerns a location names it with typed
positions: a `RuleIndex`, a `RuleSite` (a head atom's `HeadAtomPath`, or
the body), a `LiteralPath` (the
body literal, then one step per enclosing aggregate), and a `TermPath` (an
`AtomSlot` or `ExpressionTermIndex`, then one argument slot per nested triple
term or Skolem call). A cycle through negation or aggregation reports an
`UnstratifiableCycle`: the rules and predicates of the component plus the
offending `StrictDependency` — producer rule, consumer rule, consumer literal,
and whether the edge is negation or aggregation.

Each error variant has a stable kebab-case `ErrorCode` (`error.code()`, also
available as `CODE_*` associated constants), such as `unsafe-negation` or
`unstratifiable-cycle`. Codes are pinned by a census test and do not change
when a variant is renamed.

```rust
use datalog_structural_model::{
    Atom, Literal, LiteralIndex, LiteralPath, PredicateSymbol, Program,
    ProgramValidationError, Rule, RuleIndex, Term, VariableSymbol,
};

let x = Term::Variable(VariableSymbol::new("x"));
let y = Term::Variable(VariableSymbol::new("y"));
let atom = |p: &str, terms: Vec<Term>| Atom { predicate: PredicateSymbol::new(p), terms };
let error = Program::try_new(vec![Rule::new(
    atom("lonely", vec![x.clone()]),
    vec![
        Literal::Positive(atom("person", vec![x.clone()])),
        Literal::Negative(atom("knows", vec![x, y])),
    ],
)])
.unwrap_err();
assert_eq!(error.code().as_str(), "unsafe-negation");
let ProgramValidationError::UnsafeNegation { rule, literal, .. } = error else {
    unreachable!()
};
assert_eq!(rule, RuleIndex::new(0));
assert_eq!(literal, LiteralPath::top(LiteralIndex::new(1)));
```

## Validation limits

`ValidationLimits` bounds triple-term nesting depth (standard 4), rule count
(65,536), literals per rule including aggregate bodies (1,024) and Skolem depth
(64). `Program::validate` uses the standard limits; `Program::validate_within`
takes explicit ones. Each `DatalogProfile` owns its limits (`with_limits`,
`limits`), and `Program::validate_for` enforces them. It also requires weak
acyclicity (`ProfileCheckError::TerminationUncertified`) and a certified Skolem
depth within the limit. Limit errors (`rule-count-exceeded`,
`body-length-exceeded`, `triple-term-nesting-exceeded`, `skolem-depth-exceeded`)
report the limit and the value reached.

Literal counting and term-shape scanning use heap traversal through aggregate
bodies, including invalid nesting. Validation retains its error order: body
length, term-shape faults, then safety and nested-aggregate rejection. Raising
the body-length limit does not enable nested aggregates.

`Program::try_new` and `Rule::try_new` validate their owned syntax without a
prevalidation clone. On rejection they release recursive terms, expressions,
filters and aggregate bodies with heap traversal before returning the original
validation error.
