---
title: Serialization and identity
permalink: /serialization/
nav_order: 11
---
# Serialization and identity

## Serialization and checked loading

All public semantic data supports Serde directly, including symbols, nested
terms, expressions, aggregates, rules, programs, profiles and diagnostics.
JSON and Postcard are exercised; the model does not use a JSON intermediate.
Symbols serialize as exact text. Cached hashes and allocation identity are
rebuilt through the symbol constructors and never appear in serialized data.

`Program::try_new` and `Rule::try_new` validate checked construction. Their
Serde inputs use those same paths: unsafe variables, invalid Skolem placement,
excessive term nesting and cycles through negation fail on input. Standalone
`Term` and `GroundTerm` decoding checks context-free structure; rule position
and variable binding still require program validation. Raw public fields remain
available for authoring invalid source descriptions and reporting their errors;
those descriptions cannot bypass checked loading into executable programs.
Unknown semantic fields and enum variants are rejected.

```rust
use datalog_structural_model::{
    Atom, ConstantSymbol, DatalogProfile, PredicateSymbol, Program, Rule, Term,
};

let atom = Atom {
    predicate: PredicateSymbol::new("person"),
    terms: vec![Term::Constant(ConstantSymbol::new("alice"))],
};
let program = Program::try_new(vec![Rule::positive(atom, vec![])])?;
let profile = DatalogProfile::positive();
program.validate_for(&profile)?;
let bytes = postcard::to_allocvec(&program)?;
let loaded: Program = postcard::from_bytes(&bytes)?;
loaded.validate_for(&profile)?;
assert_eq!(program, loaded);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Serialized forms are pinned by exact JSON and Postcard golden files under
`tests/golden`; regenerate them deliberately with
`UPDATE_GOLDEN=1 cargo test --test golden_corpus`.

Stratification results serialize as reports. Recompute stratification from the
validated program when scheduling execution; loading a report does not certify
an executable plan. Serde encodings are neither canonical hashes (see `ProgramDigest`) nor RDF
concrete syntaxes. Callers own decoding resource budgets; this crate owns structural and
program-safety validation. Structural ceilings are typed `ValidationLimits`
(see [Validation limits](validation.md#validation-limits)).

## Program and contract digests

`Program::digest` returns a `ProgramDigest`: a 32-byte BLAKE3 content identity
of the program as authored. It is computed from a canonical preimage, never
from a Serde encoding, so JSON, Postcard and in-memory construction of the same
program give the same digest.

The preimage starts with the versioned domain tag
`datalog-structural-model/program-digest/v4`, then writes fields in a fixed
order. Every text field and every sequence is prefixed with its length as a
`u64` little-endian value, and every enum variant writes its own tag byte. As a
result:

- rule order, body literal order, argument order, group-by order and
  aggregate inner-body order are significant;
- variables, constants, triple terms and Skolem terms are distinct, so a
  variable `x` never collides with a constant `x`;
- positive, negative, filter, bind and aggregate literals and every filter,
  expression and aggregator operator are distinct;
- an atomic head writes its atom exactly as the original encoding did, so
  existing digests are unchanged; every other head form writes the count
  `u64::MAX` (never a valid text length, so never the start of an atom) and a
  form tag, then its existential variables, conjunction or disjuncts. A
  one-atom conjunction and an atom are different authored programs with
  different digests.

`ValidationContract` pairs an `EqualityMode`, `ValidationLimits` and a
`TerminationCriterion` (with its law version). `ValidationContract::digest_for`
returns a `ContractDigest` over the program digest and those parameters under
the tag `datalog-structural-model/contract-digest/v1`. The program digest
excludes them on purpose: the same program checked under different limits or
termination laws is still the same program, while a cache of validation
outcomes keys on the contract digest.

Both digests display as 64 lowercase hex characters and parse back with
`FromStr`. Digests are published identities, frozen by
`tests/digest_golden.rs`. Any change to the preimage introduces a new
domain-tag version; it never silently moves an existing digest.

```rust
use datalog_structural_model::{
    Atom, EqualityMode, PredicateSymbol, Program, ProgramDigest, Rule, Term,
    TerminationCriterion, ValidationContract, ValidationLimits, VariableSymbol,
};

let x = Term::Variable(VariableSymbol::new("x"));
let atom = |name: &str| Atom { predicate: PredicateSymbol::new(name), terms: vec![x.clone()] };
let program = Program::try_new(vec![Rule::positive(atom("q"), vec![atom("p")])])?;
let digest = program.digest();
assert_eq!(digest.to_string().parse::<ProgramDigest>()?, digest);

let contract = ValidationContract::new(
    EqualityMode::Default,
    ValidationLimits::standard(),
    TerminationCriterion::WeaklyAcyclic,
);
assert_ne!(contract.digest_for(&program).as_bytes(), digest.as_bytes());
# Ok::<(), Box<dyn std::error::Error>>(())
```

The required test job also executes fixed head and grounded-value digest vectors
on `wasm32-wasip1`, using Node 26.13.1's WASI runtime, from both the checkout and
packaged archive. This checks the same identities on a real 32-bit target;
native Linux and Windows checks cover 64-bit targets. From a checkout with the
pinned compiler, that target and Node installed, run
`python3 scripts/test-portable-digests.py`.

## Grounded value digests

`GroundTerm::digest` returns a typed `GroundTermDigest` over the exact grounded
value. Constant text is not normalized. Constants and structured values remain
distinct, including when their display text is identical. Predicates, argument
counts, argument order and nested structure participate in the identity.

The preimage uses the same length-framed BLAKE3 pipeline as program identities,
under `datalog-structural-model/ground-term-digest/v1`. A constant writes tag `0`
and its length-prefixed text. A structured value writes tag `1`, its
length-prefixed predicate, its argument count, then the grounded arguments in
order. Text lengths and counts are `u64` little-endian values. Embedded delimiter
bytes cannot merge argument boundaries. Identity does not select structural
admission limits; use the checked constructors or structural validation for that.

All three digest types support format-neutral Serde as fixed 32-byte arrays,
including inside nested JSON and binary values. This transport is separate from
the canonical hash preimage and from the lowercase hexadecimal display/parse
API. Grounded v1 identities are frozen in `tests/ground_digest.rs`; changing their
encoding requires a new domain version.

```rust
use datalog_structural_model::{ConstantSymbol, GroundAtom, GroundTerm, PredicateSymbol};

let value = GroundTerm::try_triple_term(GroundAtom {
    predicate: PredicateSymbol::new("related"),
    args: vec![GroundTerm::constant(ConstantSymbol::new("alice"))],
})?;
assert_eq!(value.digest(), value.clone().digest());
# Ok::<(), Box<dyn std::error::Error>>(())
```
