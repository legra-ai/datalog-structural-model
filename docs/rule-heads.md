---
title: Rule heads
permalink: /rule-heads/
nav_order: 2
---
# Rule heads

`Rule::head` is a `RuleHead`:

- `Atom` — one atom, plain Datalog;
- `Conjunction(HeadConjunction)` — several atoms derived from one body match;
- `Existential { variables, conjunction }` — `∃ variables . conjunction`;
- `Disjunction(HeadDisjunction)` — at least one conjunction holds;
- `Falsum` — `false`, an inconsistency constraint: the body must not match.

`HeadConjunction`, `HeadDisjunction` and `ExistentialVariables` are non-empty
by construction and by deserialization (`EmptyHeadCollection`, code
`empty-head-collection`); existential variables form a sorted set.
`Rule::new` and `Rule::positive` accept anything convertible into a
`RuleHead`, including an `Atom`.

`Rule::head_form()` returns a `HeadForm` (`Atomic`, `Conjunctive`,
`Existential`, `Disjunctive`, `Inconsistency`), a pure function of the head
with fixed precedence: falsum, then existential, then more than one disjunct,
then more than one atom, else atomic. A one-atom conjunction is therefore
atomic. There is no no-output head: an operational rule that runs its body but
emits nothing has meaning only to an evaluator, and this crate never executes
rules, so `Falsum` is the only empty head.

Every head reads as disjuncts of atoms; `HeadAtomPath` (a `HeadDisjunctIndex`
and a `HeadAtomIndex`) addresses one atom, and an atomic head is disjunct 0,
atom 0. Range restriction exempts existential variables, which must occur in
the head (`unused-existential-variable`) and must not be bound by the body
(`existential-variable-bound-in-body`). Every atom of a conjunctive,
existential or disjunctive head is a producer for stratification; `Falsum`
produces nothing.

```rust
use datalog_structural_model::{
    Atom, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    ExistentialVariables, HeadConjunction, HeadForm, PredicateSymbol, ProfileCheckError,
    Program, Rule, RuleHead, RuleIndex, Term, VariableSymbol,
};

let x = || Term::Variable(VariableSymbol::new("x"));
let y = || Term::Variable(VariableSymbol::new("y"));
let atom = |p: &str, terms| Atom { predicate: PredicateSymbol::new(p), terms };
let head = RuleHead::Existential {
    variables: ExistentialVariables::try_new([VariableSymbol::new("y")])?,
    conjunction: HeadConjunction::try_new(vec![atom("owns", vec![x(), y()])])?,
};
let program = Program::try_new(vec![Rule::positive(head, vec![atom("person", vec![x()])])])?;
assert_eq!(program.rules[0].head_form(), HeadForm::Existential);
assert_eq!(
    program.validate_for(&DatalogProfile::positive()),
    Err(ProfileCheckError::UnsupportedHeadForm {
        rule: RuleIndex::new(0),
        form: HeadForm::Existential,
    })
);
let chase = DatalogProfile::new(
    DatalogCapabilities::positive().with(DatalogFeature::ExistentialHeads),
    EqualityMode::Default,
);
program.validate_for(&chase)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```
