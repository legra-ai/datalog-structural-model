---
title: Termination
permalink: /termination/
nav_order: 5
---
# Termination

## Termination: weak acyclicity

Skolem terms, head triple terms, `BIND` and aggregates invent values, so a
recursive program can derive facts forever. `Program::check_weak_acyclicity`
builds the position graph and returns `Result<WeakAcyclicity,
TerminationViolation>`. Nodes are argument slots of atom occurrences
(`ArgumentPosition`: predicate, `AtomSlot`, `RuleIndex`, `RuleSite`). A head
variable copied from a body slot adds an ordinary edge; a value invented in the
head adds a special edge from every body slot feeding it. An existential head
variable is treated like a Skolem term over the frontier: its slot receives an
`InventionKind::Existential` special edge from every body slot binding a
non-existential head variable. Every head atom is its own occurrence. A head
slot feeds a
body slot only when the two atoms can match the same fact, so constants that
keep patterns apart also break cycles. The analysis reads only the program,
reuses the stratifier's Tarjan traversal, and is bounded by program size, never
by data.

Positive atom origins are available throughout their body scope, matching safety
validation: a `BIND` before its positive source still carries that source's
invention edges. Derived `BIND` and aggregate exports remain ordered; aggregate
inner bodies retain their independent scope. Law 4 corrects certificates that
previously lost sources occurring after a binding. Recompute cached contracts;
program digests are unchanged and contract digests include the new law.

Law 6 carries volatile value dependence through existential witnesses: a witness
has special control edges when any frontier variable is volatile-derived, even
when that variable occurs in a different head atom. The equivalent explicit
Skolem construction and existential head must both reject the recursive case.
A fixed frontier still has a finite witness set.

Volatile-derived head values need control edges even when the expression has no
variable inputs. `NOW()` is stable within one firing, but different firings may
observe different instants. Such values receive special edges from every positive
body slot of the rule, including atoms after the binding. Volatile dependence survives
nested expressions, binding aliases and aggregate exports. Constant assignments
remain finite and do not acquire these control edges.

A program is weakly acyclic when no special edge lies on a strongly connected
component. The certificate reports `skolem_depth()`, the most special edges on
any path. A violation carries the first cyclic `SpecialEdge` in canonical
order, its sorted component, and the stable code `not-weakly-acyclic`. The
criterion is a versioned `#[non_exhaustive]` `TerminationCriterion`
(`WeaklyAcyclic`, `label()` `weakly-acyclic`); its `law_version()` getter
reports the current evidence law. It is
sufficient, not necessary: a violation is not a proof of divergence.

`check_weak_acyclicity()` uses default term identity. The explicit
`check_weak_acyclicity_with_equality_mode(mode)` additionally supports equality
rewriting: it connects all occurrences of the same relation and arity because
argument terms may become equal. Default matching retains constant-pattern
separation. `validate_for` selects the profile's equality mode for this analysis.
Certificates and violations retain that mode through their `equality_mode()`
getter and serialized `equality_mode` field.

Certificates and violations carry their producing `law_version`, including in
nested JSON and Postcard reports. Decoding rejects missing or unsupported law
versions instead of relabelling old evidence under the current law. Re-run the
analysis on the authored program to obtain current evidence.

```rust
use datalog_structural_model::{
    Atom, ConstantSymbol, InventionKind, PredicateSymbol, Program, Rule, Term, VariableSymbol,
};

let x = Term::Variable(VariableSymbol::new("x"));
let next = Term::Skolem { name: ConstantSymbol::new("next"), args: vec![x.clone()] };
let node = |term| Atom { predicate: PredicateSymbol::new("node"), terms: vec![term] };
let program = Program { rules: vec![Rule::positive(node(next), vec![node(x)])] };
let violation = program.check_weak_acyclicity().unwrap_err();
assert_eq!(violation.code().as_str(), "not-weakly-acyclic");
assert_eq!(violation.edge().kind, InventionKind::Skolem);
```
