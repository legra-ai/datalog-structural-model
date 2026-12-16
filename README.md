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

## Rule heads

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

## Validation and stratification

`Program::validate` checks range restriction, variable safety, supported
expression structure, and the absence of cycles through negation. A valid
program can be passed to a forward or backward evaluator. `Program::stratify`
exposes the calculated strata when an evaluator needs to schedule them.

The dependency graph uses strongly connected components and preserves the
distinction between positive and negative dependencies. A recursive positive
cycle is valid; a cycle that contains a negated dependency is rejected.

### Negated conjunctions and local variables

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
[`scoped_negation` tests](tests/scoped_negation.rs) check these boundaries and
JSON/Postcard loading. This is an existing Datalog representation, not a general
implementation of [SPARQL `NOT EXISTS`](https://www.w3.org/TR/sparql11-query/#neg-notexists)
or its substitution, unbound-variable, and expression-error semantics.


### Error locations and codes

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
(see below).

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

### Typed aggregate computations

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

### Sampling and string concatenation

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

## Triple-term adapter conventions

`Term::TripleTerm` contains a generic structured `Atom`. The RDF reasoning
catalogue's convention uses a fixed `urn:rdf-reasoning:triple` relation with
three ordered operands `[subject, predicate, object]`, recursively. The RDF
predicate can be a bound variable because it is an operand, distinct from the
fixed Datalog relation symbol. A two-operand atom with its RDF predicate in the
relation symbol is a different structure; the model does not translate it.

Checked construction and nested JSON/Postcard preserve all three operands and
reject unbound variables, including a nested predicate variable. Programs need
the explicit `TripleTerms` capability. These checks do not implement term
construction or unification, validate RDF term domains/scope, or certify an
entailment regime. Adapters own those contracts. Display text is not identity.

## Ordered error-selecting expressions

`BindExpr::Coalesce` represents an ordered list of expressions. An evaluator
implementing it selects the first successfully evaluated operand and skips the
remaining operands. If no operand succeeds, including an empty list, the
expression is undefined. It requires the exact `BindingKind::Coalesce`
capability. Representation does not declare executor support.

Variable safety, capability discovery, structural limits, and termination
analysis inspect every operand conservatively, including operands that might
be skipped during execution. Existing bound-variable requirements still apply;
this operation does not admit otherwise unbound variables. JSON and Postcard
retain operand order, and the canonical program digest distinguishes it from
concatenation and from reordered operands.

## Boolean predicate results in bindings

`BindExpr::Boolean(Box<BuiltinFilter<BindExpr>>)` represents a predicate result as a
value inside a binding expression, including a `Coalesce` operand. Both defined
true and false results produce Boolean values; an undefined result remains
undefined. This differs from a body filter, which retains only true candidates.
Evaluators own the Boolean term encoding, typed comparisons and three-valued
composition rules. Model support does not implement evaluation.

Profiles must declare `BindingKind::Boolean`, every nested `FilterKind` and
every scalar binding operation. Variable safety and structural limits inspect
all predicate operands recursively. `BuiltinFilter` defaults to term operands
for body filters; Boolean binding predicates select `BindExpr` operands instead.
Fallible scalar computations stay inside their Boolean or `Coalesce` evaluation
context, without hoisting them into earlier bindings. Logical composition keeps
its predicate tree and evaluation errors remain subject to the evaluator's
three-valued rules.
The existing conservative BIND invention analysis
continues to apply; this addition does not introduce finite-range proof analysis.
JSON/Postcard and canonical digests retain the predicate operation and operand
order. Exhaustive consumers of `BindExpr` and `BindingKind` must handle the new
variant and reject it when unsupported.

## Conditional expressions

`BindExpr::If { condition, then_branch, else_branch }` represents conditional
selection. An evaluator interprets the condition's effective Boolean value and
evaluates only the selected branch. An undefined condition makes the whole
expression undefined; it does not select `else_branch`. Effective Boolean value
and term encoding remain evaluator contracts. This matches the functional form
of [SPARQL IF](https://www.w3.org/TR/sparql11-query/#func-if), without declaring
executor support.

Profiles require `BindingKind::If` and every nested operation. Variable safety,
structural limits and conservative termination analysis inspect all three
children, including a branch that execution might skip. JSON/Postcard and the
program digest retain condition and branch order. Exhaustive consumers must
handle the new operation and reject it when unsupported.

## Deterministic seeded blank nodes

`BindExpr::BNode(seed)` describes deterministic blank-node construction from a
string seed. Equal seed values identify the same result across rule firings
within one materialization scope. The evaluator owns seed validation,
separation between scopes and term encoding; the model does not allocate nodes.

[SPARQL `BNODE(string)`](https://www.w3.org/TR/sparql11-query/#func-bnode)
shares an identity for equal strings within one solution mapping and separates
identities belonging to different query solutions. A query adapter must supply
that solution scope explicitly. It cannot assume that the seeded rule
constructor already implements that lifecycle, or reinterpret a fixed seed as
per-call allocation under the same capability.

Conservative analysis treats seed-dependent results as ordinary `BIND`
invention. A fixed seed adds no invocation-control edge; a nested clock still
contributes its control edges. Rejection for a recursive changing seed is a
sufficient-criterion failure, not proof that every evaluator diverges. The
packaged `seeded_blank_nodes` tests retain checked transport, exact capability,
variable scope, operation tag and analysis behavior. They do not execute an
allocator or establish a query engine's blank-node lifecycle.

## Exact term identity

`BuiltinFilter::SameTerm(left, right)` represents exact identity of resolved
terms, with its own `FilterKind::SameTerm` capability. Support for `Eq` does not
admit this operation. Value coercion or numeric promotion does not establish
term identity. For RDF adapters this is the
[SPARQL sameTerm](https://www.w3.org/TR/sparql11-query/#func-sameTerm) contract:
terms with equal interpreted values can still have different term identities.
The evaluator owns its term representation, including literal metadata,
blank-node scope and the terms supplied under its selected equality mode.

This model does not decode constant payloads or execute identity comparisons.
Safety and structural limits inspect both operands, and JSON/Postcard and
canonical digests preserve the operation and operand order. Existing operation
identities remain unchanged. Exhaustive filter consumers must handle the new
variant and reject it when unsupported.

## Compiling complete filter expressions

A source filter can test an arbitrary scalar's
[effective Boolean value](https://www.w3.org/TR/sparql11-query/#ebv).
An adapter can use the existing `If` operation to materialize that condition,
then guard its fresh result with `SameTerm`:

```rust
use datalog_structural_model::{BindExpr, BuiltinFilter, Literal, Term, VariableSymbol};

fn condition_guard(
    expression: BindExpr,
    target: VariableSymbol,
    true_value: Term,
    false_value: Term,
) -> [Literal; 2] {
    [
        Literal::Bind {
            var: target.clone(),
            expr: BindExpr::If {
                condition: Box::new(expression),
                then_branch: Box::new(BindExpr::Term(true_value.clone())),
                else_branch: Box::new(BindExpr::Term(false_value)),
            },
        },
        Literal::Filter(BuiltinFilter::SameTerm(Term::Variable(target), true_value)),
    ]
}
```

The adapter supplies its actual Boolean true/false terms; this model does not
interpret constant payloads. The target must be fresh. Insert materialization after any derived `BIND`
outputs or aggregate exports referenced by the condition; positive body atoms
remain visible throughout their scope. An undefined condition remains
undefined. Boolean datatype casting is a different operation.

For compound conditions, keep every fallible scalar inside its complete
`Boolean` predicate tree. A scalar used as a Boolean operand can be represented
by `SameTerm(If(scalar, true_value, false_value), true_value)` within that tree.
Materialize the whole expression once before the final guard. Hoisting an
individual fallible operand into an earlier body binding can remove a candidate
before an enclosing `Or` handles its undefined result: the standard
[logical error table](https://www.w3.org/TR/sparql11-query/#evaluation) permits
`error || true` to be true.

Profiles must support `If`, `SameTerm` and every operation in the complete
expression. The packaged `filter_expression_normalization` tests check
transport, scope, exact requirements, structural limits and conservative
termination. They establish representability; evaluators still own Boolean
semantics and execution.

## Literal metadata and construction

`BindExpr::Datatype(operand)` represents the datatype IRI of a literal
expression, following the [DATATYPE functional contract](https://www.w3.org/TR/sparql11-query/#func-datatype).
An implementing evaluator recognizes literals, obtains their datatype metadata,
and encodes the resulting IRI. Nonliteral or undefined operands give an undefined
result. This operation reads metadata; it does not validate lexical forms or
interpret datatype values.

Profiles require the exact `BindingKind::Datatype` capability and every nested
operation. `Lang` support does not admit datatype access. Variable safety,
structural limits and conservative termination analysis inspect the complete
operand, including inside a `Coalesce` expression. Existing tags and digests
remain unchanged. Exhaustive binding consumers must handle the appended variant
or reject it explicitly; representation does not establish runtime support.

`BindExpr::StrDt(lexical, datatype)` and `BindExpr::StrLang(lexical, language)`
represent [typed](https://www.w3.org/TR/sparql11-query/#func-strdt) and
[language-tagged](https://www.w3.org/TR/sparql11-query/#func-strlang) literal
construction. Each requires its exact `BindingKind` and both operands' nested
capabilities. Evaluators check argument kinds, IRI/language metadata and result
encoding. Constructing a typed literal does not assert lexical membership in
its datatype's value space. Both operands participate in safety and termination
analysis, including when nested under `Datatype` or `Coalesce`. Existing `Lang`,
`Iri`, or `Datatype` support does not admit these constructors.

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

## Semantic similarity expressions

`BindExpr::SemanticSimilarity(left, right)` records a two-string semantic
similarity operation. The selected evaluator owns string admission, embedding
model selection and revision, resource lifecycle, numerical evaluation and
undefined-result handling. A successful evaluation returns a 32-bit
floating-point score in `[-1, 1]`. This crate does not load embeddings or
compute scores.

The operation requires the exact `BindingKind::SemanticSimilarity` capability.
Its ordered operands participate in scope checks, structural limits, transport
and canonical identity. External model configuration is not part of the program
digest; execution caches must separately bind the model and evaluator context.
Termination analysis conservatively treats its result as context-driven value
invention even with constant operands. An IR certificate cannot certify external
model stability or runtime execution support.

This adds public `BindExpr` and `BindingKind` variants. Exhaustive consumers must
handle the new operation or explicitly reject it before execution. Existing
variant encodings and canonical identities retain their meaning.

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

### Boolean datatype conversion

`BindExpr::CastBoolean(operand)` records Boolean datatype conversion with its
own `BindingKind::CastBoolean` capability. It retains nested scalar context and
is distinct from `Boolean` predicate materialization and `If` effective Boolean
value. Testing a nonempty string and converting its lexical value to a Boolean
are different operations. The selected evaluator owns admissible source
datatypes, lexical validation and Boolean term encoding under its
[constructor contract](https://www.w3.org/TR/sparql11-query/#FunctionMapping).
The model does not execute conversions or establish datatype value membership.

### Date-time datatype conversion

`BindExpr::CastDateTime(operand)` records date-time datatype conversion with its
own `BindingKind::CastDateTime` capability. The evaluator owns supported source
datatypes, lexical validation, timezone treatment and result encoding under its
[constructor contract](https://www.w3.org/TR/sparql11-query/#FunctionMapping).
Casting reads no clock and inserts no implicit timezone. Nested clock operands
still remain visible to conservative analysis. Together with the numeric,
string and Boolean casts, this completes representation of the seven
constructor targets in the SPARQL 1.1 table; it does not certify their execution.

### Integer division, remainder and unary plus

`BindExpr::IntegerDiv`, `Mod` and `Pos` record separate arithmetic operations
and exact capabilities. Integer division produces an integer quotient;
remainder and unary plus retain their distinct arithmetic contracts. Ordinary
`Div`, `Neg` or `Term` support does not admit these operations. Evaluators own
supported datatypes, precision, special values, undefined results and encoding
under the [arithmetic operator contracts](https://www.w3.org/TR/xpath-functions-31/#op.numeric).
Operands retain nested scalar context; validation does not execute arithmetic.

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


### Per-call value generators

`BindExpr::Rand`, `Uuid`, `StrUuid`, and `FreshBNode` represent the nullary
[SPARQL function forms](https://www.w3.org/TR/sparql11-query/#func-rand).
`FreshBNode` selects zero-argument `BNODE()`; the existing `BNode` keeps its
operand. Each form requires its exact `BindingKind` capability. Runtime adapters
own random sources, fresh UUID/blank-node allocation, scope and term encoding.
The model performs no generation and establishes no executor support.

Law 6 conservatively treats generated head values like per-firing clock values:
no finite range is assumed, and every positive body slot supplies an invocation
control edge. Dependence survives nested scalar contexts, aliases, aggregate
results/group keys, and existential frontiers. An unused generated value does
not invent a copied head value. Rejection is a sufficient-criterion failure,
not proof that every execution diverges. Lazy expression contexts stay authored.

Certificates and violations require law 6 and reject law-5 evidence. Contract
digests change because the law is an explicit input; historical law vectors stay
frozen. Existing program/ground preimages and operation tags are unchanged.

## Mathematical scalar expressions

The IR declares 30 additional operations with exact `BindingKind` capabilities:

- Unary: `Sqrt`, `Cbrt`, `Log`, `Log10`, `Log2`, `Exp`, `Exp10`, `Exp2`,
  `Sin`, `Cos`, `Asin`, `Acos`, `Tan`, `Atan`, `Sinh`, `Cosh`, `Tanh`,
  `Asinh`, `Acosh`, `Atanh`, `Erf`, `Erfc`, `Gamma`, and `Lgamma`.
- Binary: `Pow(base, exponent)`, `Hypot(left, right)`, and
  `Atan2(vertical, horizontal)`.
- Constant: `Pi`.
- Variadic scalar extrema: `MinFn` and `MaxFn`. These inspect expression
  operands; aggregate `Min`/`Max` fold relation groups instead.

Fixed operand counts are part of the Rust and Serde shapes. Empty scalar-extrema
lists remain authored expressions whose undefined-result behavior belongs to the
selected evaluator. Nested operands retain their variable scope, precise feature
requirements and surrounding lazy/Boolean context. Recursive numeric invention
and nested per-call generators remain subject to the existing termination law;
`Pi` is a fixed mathematical constant, not a volatile generator.

This crate does not perform numeric evaluation. The consumer owns numeric domains,
precision, promotion, ordering, domain errors and result encoding. Existing
arithmetic support does not imply support for these operations. Consumers must
update exhaustive matches or reject their exact capabilities. Existing expression
and capability tags and existing program identities are preserved; new operations
append tags 57 through 86.


## Temporal accessors

`Years`, `Months` and `Days` select duration components independently of the
calendar `Year`, `Month` and `Day` operations. `DurationMonths` and
`DurationSeconds` select the two total components of a duration value.
`TimeOnTimeline` uses decimal seconds from the calendar timeline origin,
and `DayOfWeek` selects the local ISO weekday (Monday 1 through Sunday 7).
These unary expressions neither read a clock nor choose a timezone. Their
selected evaluator owns admissible datatypes, the timeline mapping, timezone
uncertainty, exact arithmetic and undefined results. All operand variables and
features remain visible in nested Boolean, conditional and aggregate contexts.
Structural representation does not provide temporal execution support.


## Explicit timezone adjustment

`BindExpr::ToTimezone(TimezoneAdjustment)` retains a required temporal-value
expression and an optional target-timezone expression. `TimezoneAdjustment::new`
constructs the operands; `value()` and `timezone()` borrow them. No target means
remove the timezone while preserving the local value. A present target attaches
an offset to an unzoned value or adjusts a zoned value under the selected temporal
contract. Date-time adjustment preserves the instant; other datatypes have their
own adjustment rules. An undefined target stays an undefined result; it does not
become offset removal. Both operands stay inside the scalar expression context.

Source adapters with an implicit timezone must supply it explicitly; this model
does not select a host timezone. Evaluators own datatype support, target-offset
validation, precision, encoding and undefined-result behavior. Representation
does not provide temporal execution or datatype parsing.


## Numeric term predicates

`BuiltinFilter::IsInteger` selects integer-family literal datatypes, while
`IsDecimal` selects the exact `xsd:decimal` datatype. These are separate from
`IsNumeric`, numeric value equality and datatype conversion; each requires its
own exact `FilterKind` capability. The predicates support both term operands
and nested scalar operands inside `BindExpr::Boolean`. Operand scope, nested
requirements and structural limits remain visible without hoisting evaluation
out of Boolean, conditional or coalescing contexts.

The evaluator owns RDF term classification, supported datatype families and
undefined-result behavior. This structural model neither parses constant
payloads nor implements these predicates in a reasoner.


## Expression definedness

`BuiltinFilter::Bound` observes one operand result. Any defined value produces
true, including false, zero and values without an effective Boolean value. An
undefined expression result produces false. The operation retains the operand
inside its current expression context; it neither coerces the operand to a
Boolean nor interprets constant payloads. Operational failures must propagate
rather than being converted to false.

Use term operands for body predicates and `BuiltinFilter<BindExpr>` inside
`BindExpr::Boolean` for arbitrary scalar operands. `FilterKind::Bound` is an
exact capability independent of term classification. Static rule safety is
unchanged: every referenced variable must have a source in its rule scope,
even underneath definedness. Query adapters with possibly unbound variables
must resolve their query-binding semantics before constructing this rule IR.
The selected evaluator owns value/undefined results and execution support.

## Explicit IRI bases

`BindExpr::IriWithBase(value, base)` retains two independent expressions, in
value-then-base order. `BindingKind::IriWithBase` is an exact capability; unary
`Iri(value)` support does not admit it. The unary form uses the selected
evaluator's context. Source adapters must retain an explicit base as an operand
rather than concatenate strings or hoist its evaluation out of lazy expressions.

The evaluator owns admissible source/base terms, absolute-base validation, IRI
reference resolution, result encoding, and undefined results. The model does not
resolve references or choose a default base. It does not prescribe eager
evaluation of both operands or base handling when the value is already absolute.
Static scope, structural limits, capability discovery, invocation controls and
identity conservatively traverse both operands, including a fallible base.
Operand order and base value participate in the canonical program digest.

## General term strings and URI escaping

`BindExpr::TermString(value)` requests a string representation of an arbitrary
RDF term, including a blank node. It is distinct from `Str` lexical extraction
and `CastString` datatype conversion. The selected evaluator owns term
classification, string formatting, blank-node scope and result encoding; the
model's `Term::Display` is not the implementation or a serialization guarantee.

`IriToUri(value)` records [XPath IRI-to-URI conversion](https://www.w3.org/TR/xpath-functions-31/#func-iri-to-uri).
It preserves URI delimiters and percent signs while percent-encoding non-ASCII
and characters invalid in URI/IRI strings. It does not establish IRI validity.
`EscapeHtmlUri(value)` records [XPath HTML URI escaping](https://www.w3.org/TR/xpath-functions-31/#func-escape-html-uri),
which preserves printable ASCII, including spaces, and escapes other characters
as UTF-8 octets. This operation is distinct from HTML entity escaping.
`EncodeForUri` remains component encoding, which also escapes URI delimiters.
For example, these three operations treat spaces and delimiters differently;
an adapter must preserve the selected operation rather than replace it with
another encoding policy.

Each conversion has its own `BindingKind` capability. Support for existing
string operations does not admit these operations. Scope, structural limits,
invocation controls and identity retain the nested operand. Undefined operands
remain inside enclosing expression contexts; they are not implicitly converted
to the XPath empty sequence or an empty string. Evaluators own source literal
metadata, typed result encoding and error handling. This crate implements no
term stringifier, parser, percent-encoding algorithm or expression evaluation.

## Datatype cast targets

Every unary datatype cast records an exact target and retains its operand in
place. Each needs its own `BindingKind`; support for one cast does not admit
another. These targets follow the [XSD datatype vocabulary](https://www.w3.org/TR/xmlschema11-2/#built-in-datatypes)
and the selected evaluator's [casting contract](https://www.w3.org/TR/xpath-functions-31/#casting).

| Target | Binding expression |
| --- | --- |
| `xsd:integer` | `CastInteger(value)` |
| `xsd:decimal` | `CastDecimal(value)` |
| `xsd:double` | `CastDouble(value)` |
| `xsd:float` | `CastFloat(value)` |
| `xsd:string` | `CastString(value)` |
| `xsd:boolean` | `CastBoolean(value)` |
| `xsd:dateTime` | `CastDateTime(value)` |
| `xsd:anyURI` | `CastAnyUri(value)` |
| `xsd:date` | `CastDate(value)` |
| `xsd:dateTimeStamp` | `CastDateTimeStamp(value)` |
| `xsd:dayTimeDuration` | `CastDayTimeDuration(value)` |
| `xsd:duration` | `CastDuration(value)` |
| `xsd:gDay` | `CastGDay(value)` |
| `xsd:gMonth` | `CastGMonth(value)` |
| `xsd:gMonthDay` | `CastGMonthDay(value)` |
| `xsd:gYear` | `CastGYear(value)` |
| `xsd:gYearMonth` | `CastGYearMonth(value)` |
| `xsd:time` | `CastTime(value)` |
| `xsd:yearMonthDuration` | `CastYearMonthDuration(value)` |

`CastAnyUri` selects a literal datatype, distinct from RDF IRI construction or
URI character escaping. Date/time and duration targets remain distinct even
when their admitted source types overlap. `dateTimeStamp` has a timezone-required
value domain; the selected evaluator applies its source-to-target conversion rules.

The evaluator owns admissible source-target pairs, lexical validation, numeric
precision/range and special values, calendar/duration/timezone semantics, result
encoding and undefined results. The model chooses neither machine integer width
nor a decimal implementation. Cast nodes read no clock and insert no implicit
timezone; explicit nested clock or generator operands retain their controls.
Undefined results remain within enclosing scalar contexts. This crate records
operations without implementing parsers, conversion algorithms or value membership.

### Geographic distance expression

`BindExpr::GeoDistance(GeographicDistance::new(latitude_a, longitude_a,
latitude_b, longitude_b))` records two latitude/longitude pairs in decimal
degrees and a great-circle distance in metres using the Haversine formula.
`BindingKind::GeoDistance` is a separate exact capability; numeric or
trigonometric capabilities alone do not admit this expression. Every coordinate
remains an independent scalar operand for scope, validation, nested requirements,
invocation controls, and canonical structural identity. Operand roles and order
are retained even though a selected value-level distance function may be symmetric.

The evaluator selects the Earth radius, supported numeric types, coordinate
range checks, precision, result datatype and encoding, and undefined-result
policy. The structural model preserves opaque and fallible operands inside lazy
contexts; it performs no coordinate parsing or geographic calculation. Exhaustive
`BindExpr` and `BindingKind` matches must add this variant before adoption.

### Temporal component construction

`BindExpr::ConstructTemporal(TemporalConstructor::...)` records calendar or
duration construction from named scalar component expressions, separately from
unary `Cast...` conversions. Each target requires its own
`BindingKind::Construct...` capability; support for a cast or a different target
does not admit it.

| Constructor | Required components | Optional component |
| --- | --- | --- |
| `Duration` | `years`, `months`, `days`, `hours`, `minutes`, `seconds` | none |
| `YearMonthDuration` | `years`, `months` | none |
| `DayTimeDuration` | `days`, `hours`, `minutes`, `seconds` | none |
| `DateTime` | `year`, `month`, `day`, `hour`, `minute`, `second` | `offset` |
| `DateTimeStamp` | `year`, `month`, `day`, `hour`, `minute`, `second`, `offset` | none |
| `Time` | `hour`, `minute`, `second` | `offset` |
| `Date` | `year`, `month`, `day` | `offset` |
| `GDay` | `day` | `offset` |
| `GMonth` | `month` | `offset` |
| `GMonthDay` | `month`, `day` | `offset` |
| `GYearMonth` | `year`, `month` | `offset` |
| `GYear` | `year` | `offset` |

An omitted calendar offset (`None`) represents an unzoned local value, with no
implicit timezone lookup. `DateTimeStamp` requires a non-null offset expression.
A present expression that evaluates to undefined differs from omission and stays
inside its enclosing lazy expression. All required components, and any present
offset, participate in scope, exact capability discovery, limits, invocation
controls and ordered structural identity.

Evaluators own component/offset value types and ranges, calendar validity,
normalization, duration sign rules, precision, result datatype/encoding and
undefined or operational-error handling. This model neither parses components
nor computes temporal values. Exhaustive `BindExpr`, `BindingKind` and
`TemporalConstructor` matches must handle the new contracts before adoption.
