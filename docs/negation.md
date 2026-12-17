---
title: Negation
permalink: /negation/
nav_order: 4
---
# Negation

## Negated conjunctions and local variables

`Literal::Negative` tests one atom with already-bound variables. It does not
introduce local variables. A compiler can express a range-restricted negated
conjunction with a fresh auxiliary predicate:

```text
local_witness(x) <- edge(x, y), marked(y).
answer(x) <- eligible(x), not local_witness(x).
```

The shared `y` stays inside the witness rule; only the correlation variable `x`
is projected. The witness relation must be closed before the answer rule runs.
Negating each inner atom separately would change the formula. With
`edge(alice, bob)` and only `marked(carol)`, there is no witness for `alice`.

```rust
use datalog_structural_model::{Atom, Literal, PredicateSymbol, Program, Rule, Term, VariableSymbol};
fn atom(name: &str, vars: &[&str]) -> Atom {
    Atom {
        predicate: PredicateSymbol::new(name),
        terms: vars.iter().map(|v| Term::Variable(VariableSymbol::new(*v))).collect(),
    }
}
let program = Program::try_new(vec![
    Rule::new(atom("local_witness", &["x"]), vec![
        Literal::Positive(atom("edge", &["x", "y"])),
        Literal::Positive(atom("marked", &["y"])),
    ]),
    Rule::new(atom("answer", &["x"]), vec![
        Literal::Positive(atom("eligible", &["x"])),
        Literal::Negative(atom("local_witness", &["x"])),
    ]),
])?;
assert_eq!(program.stratify()?.rule_stratum, vec![0, 1]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

A conjunction with no correlation variables can use a nullary witness atom.
Every projected variable must still be range-restricted in the witness rule.
The compiler owns fresh predicate names and correct correlation analysis.
Normalization retains stratified-negation capability requirements, recursive
negation rejection, and the `SameAs` restriction. The packaged
[`scoped_negation` tests](https://github.com/legra-ai/datalog-structural-model/blob/main/tests/scoped_negation.rs) check these boundaries and
JSON/Postcard loading. This is an existing Datalog representation, not a general
implementation of [SPARQL `NOT EXISTS`](https://www.w3.org/TR/sparql11-query/#neg-notexists)
or its substitution, unbound-variable, and expression-error semantics.
