---
title: Binding and filter expressions
permalink: /expressions/
nav_order: 8
---
# Binding and filter expressions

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

## Triple-term functions

`BindExpr::TripleTermFunction(TripleTermFunction)` represents the SPARQL 1.2
triple-term functions over scalar operands: `Triple { subject, predicate,
object }` for [`TRIPLE`](https://www.w3.org/TR/sparql12-query/#func-triple),
and `Subject`, `Predicate` and `Object` for the
[`SUBJECT`](https://www.w3.org/TR/sparql12-query/#func-subject),
[`PREDICATE`](https://www.w3.org/TR/sparql12-query/#func-predicate) and
[`OBJECT`](https://www.w3.org/TR/sparql12-query/#func-object) accessors.
`BuiltinFilter::IsTriple` represents
[`isTRIPLE`](https://www.w3.org/TR/sparql12-query/#func-isTriple). Each
operation requires its exact `BindingKind::Triple`, `Subject`, `Predicate`,
`Object` or `FilterKind::IsTriple` capability; the structural `TripleTerms`
capability neither admits nor is required by them.

Under SPARQL 1.2, construction is undefined when the subject is not an IRI or
blank node, the predicate is not an IRI, or the object is not an RDF term, and
each accessor is undefined when its operand is not a triple term. The evaluator
owns term classification, triple-term encoding and identity, blank-node scope
and undefined-result handling. These computed values are distinct from the
authored `Term::TripleTerm` structure and its adapter convention above; the
program digest distinguishes them. Every operand participates in scope checks,
nested capability discovery and structural limits, and JSON/Postcard preserve
operand roles. Termination analysis treats a constructed or extracted value as
an ordinary `BIND` result over its operand variables, so recursive construction
is refused as value invention.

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

`BindExpr::LangDir(value)` and `BindExpr::StrLangDir { lexical, language,
direction }` represent the SPARQL 1.2 functions
[`LANGDIR`](https://www.w3.org/TR/sparql12-query/#func-langdir) and
[`STRLANGDIR`](https://www.w3.org/TR/sparql12-query/#func-strlangdir) for
literals with a base direction. Each requires its exact `BindingKind`; `Lang`
and `StrLang` support does not admit them. `LANGDIR` gives an empty string for a
literal without a base direction and is undefined for other terms. `STRLANGDIR`
is undefined for a direction other than `ltr` and `rtl` and for an empty
language tag. The evaluator owns these checks and the literal encoding. Every
operand participates in safety, structural limits and termination analysis.

`BuiltinFilter::HasLang` and `BuiltinFilter::HasLangDir` represent the
conditions [`hasLANG`](https://www.w3.org/TR/sparql12-query/#func-haslang) and
[`hasLANGDIR`](https://www.w3.org/TR/sparql12-query/#func-haslangdir), with
their exact `FilterKind`. They are false for a term that is no literal, and
undefined only if their operand is. `isLITERAL` and `DATATYPE` can say the same,
but only with the operand written twice, so that nested uses would double.

The digest tags of all four are appended, so existing digests remain unchanged.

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

## Membership filters

`BuiltinFilter::In { value, candidates }` and `BuiltinFilter::NotIn { value,
candidates }` represent SPARQL 1.1 [`IN`](https://www.w3.org/TR/sparql11-query/#func-in)
and [`NOT IN`](https://www.w3.org/TR/sparql11-query/#func-not-in). `In` is true
when the value equals some candidate, false when every comparison is false, and
otherwise undefined; an empty list is false. `NotIn` is true when the value
differs from every candidate, false when some comparison is true, and otherwise
undefined; an empty list is true. Each requires its own exact `FilterKind::In`
or `FilterKind::NotIn` capability; `Eq`, `Ne`, `Or` and `Not` support does not
admit them, and the program digest distinguishes them from an equivalent `Or`
chain or a negated `In`.

The tested value and every candidate participate in variable safety, nested
capability discovery and structural limits, both as body filters over terms and
inside `BindExpr::Boolean` over scalar operands. JSON and Postcard retain
candidate order and duplicates, and the canonical digest binds them. The
evaluator owns value equality, comparison order, short-circuiting and
undefined-result handling; this model does not compare or deduplicate values.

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
