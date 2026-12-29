---
title: Getting started
permalink: /getting-started/
nav_order: 1
---
# Getting started

## A small rule program

```rust
use datalog_structural_model::{
    Atom,
    ConstantSymbol,
    Literal,
    PredicateSymbol,
    Program,
    Rule,
    Term,
    VariableSymbol,
};

let person = PredicateSymbol::new("person");
let ancestor = PredicateSymbol::new("ancestor");
let x = VariableSymbol::new("x");
let y = VariableSymbol::new("y");
let z = VariableSymbol::new("z");

let parent_xy = Atom {
    predicate: PredicateSymbol::new("parent"),
    terms: vec![Term::Variable(x.clone()), Term::Variable(y.clone())],
};
let ancestor_yz = Atom {
    predicate: ancestor.clone(),
    terms: vec![Term::Variable(y), Term::Variable(z.clone())],
};
let ancestor_xz = Atom {
    predicate: ancestor,
    terms: vec![Term::Variable(x), Term::Variable(z)],
};

let program = Program {
    rules: vec![Rule::new(
        ancestor_xz,
        vec![Literal::Positive(parent_xy), Literal::Positive(ancestor_yz)],
    )],
};

program.validate().expect("the rule is safe and stratifiable");
assert_eq!(person.as_str(), "person");
assert_eq!(ConstantSymbol::new("example").as_str(), "example");
```

The rule model is deliberately separate from execution. A caller may build a
program in memory because a rule program is a finite description, but the
facts matched by that program are not part of this crate and must not be
materialized here.

## New kinds

Patch releases can add new kinds of terms, literals, filters, expressions,
aggregates, features and errors. All public enums are `#[non_exhaustive]`, so a
`match` on one of them needs a fallback (`_ =>`), and a new kind does not stop
your code from compiling. Refuse a kind that you do not know with an error: if
you skip it, conclusions can be missing without a message.

- `kind_name()` gives a name for that error, for example of a `Term` or a `Literal`.
- Compare `KIND_NAMES` with a list of your own in a test, and you notice a new
  kind when you update this crate.
- `BuiltinFilter::visit_terms` and `BindExpr::visit_terms` also find the terms
  in a kind of filter or expression that you do not know.

## Scope

This crate contains rule-program data structures and pure validation only. It
does not provide a parser or CST for a Datalog source language, and it does not
define an execution runtime. Those are separate layers so that parsers can
stream source tokens and evaluators can stream facts and results without
turning this IR crate into an in-memory data engine.
