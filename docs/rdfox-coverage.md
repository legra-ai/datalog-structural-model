---
title: Rule features compared with RDFox
permalink: /rdfox-coverage/
nav_order: 12
---
# Rule features compared with RDFox

This page compares two lists of features: what the documentation of
[RDFox](https://docs.oxfordsemantic.tech/reasoning.html) describes for its rules, and what the
types of this crate can hold. It helps you to see if a rule from there can be written as a
`Program` here.

It says nothing about quality, speed, correctness or conformance of either one. RDFox was not
run for this page. All statements about it come from its public documentation, release 7.7a, in our
own words. Each row names the page and the day on which we read it. RDFox is a product of Oxford
Semantic Technologies, which has no part in this page.

This crate does not read the text form of RDFox rules, and it does not run rules.

## Status

- **Represented**: a type or variant of this crate holds the feature, and a test covers it.
- **Boundary**: this crate can hold it, but an adapter must rewrite the rule first, or the
  evaluator decides an important part of the meaning.
- **Not represented**: there is no type for it.

## Summary

The numbers count the rows of the [inventory](#inventory) below.

<!-- rdfox-summary:start -->
| Group | Represented | Boundary | Not represented |
| --- | ---: | ---: | ---: |
| Rules and atoms | 6 | 5 | 2 |
| `BIND` and `FILTER` | 2 | 3 | 0 |
| Negation | 1 | 3 | 0 |
| Aggregates | 17 | 0 | 0 |
| Order of rules, equality and constraints | 4 | 3 | 1 |
| Operators and tests | 11 | 3 | 0 |
| Functions on terms and text | 20 | 0 | 0 |
| Numbers, dates and places | 11 | 0 | 0 |
| Rules from other languages | 0 | 0 | 2 |
<!-- rdfox-summary:end -->

There is no percentage, on purpose. We chose how to split features into rows: one row holds five
hash functions, another holds only `SUM`. Rows also differ in weight, because negation matters more
than a rounding function. A share of all rows would mostly show how we split them. The counts for
each group show where the differences are.

`python3 scripts/test_rdfox_coverage.py` counts the rows again and fails when the summary differs.

## Inventory

Features that the documentation describes for rules.

<!-- rdfox-inventory:start -->
### Rules and atoms

| Feature | Documentation | Read on | Status | Evidence | Note |
| --- | --- | --- | --- | --- | --- |
| Rule with a head and a list of body formulas that must all hold | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `Rule`, `Program`; `tests/serde_programs.rs` | |
| Facts, and rules with an empty body | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `Rule`; `tests/validation_limits.rs` | Both are a `Rule` with an empty body. The model does not keep them apart. |
| Several atoms in one head | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `RuleHead::Conjunction`; `tests/rule_heads.rs` | |
| Atom over a named table with any number of columns | [General atom](https://docs.oxfordsemantic.tech/reasoning.html#general-atom) | 2026-12-28 | Represented | `Atom`, `PredicateSymbol`; `tests/tuple_dependencies.rs` | The evaluator connects the name to a table. |
| Triple atom on the default graph, in three spellings | [Default graph atom](https://docs.oxfordsemantic.tech/reasoning.html#default-graph-atom) | 2026-12-28 | Boundary | `Atom` with three terms | The adapter chooses the predicate symbol and maps the three spellings to one form. |
| Triple atom in a named graph, in head or body; the graph is any term, also a variable | [Named graph atom](https://docs.oxfordsemantic.tech/reasoning.html#named-graph-atom) | 2026-12-28 | Boundary | `Atom` with four terms; `src/stratify/tests.rs` | The graph is an ordinary term. There is no separate place for it. |
| Body atom over an external data source | [Data source tuple tables](https://docs.oxfordsemantic.tech/data-sources.html#data-source-tuple-tables) | 2026-12-28 | Boundary | `Atom` | The atom is the same. The model does not know that such a table may only be used in a body, or that some columns need a value first. The definition of the table is not part of a rule. |
| Variables, IRIs and literals as terms | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `Term::Variable`, `Term::Constant`; `tests/variable_analysis.rs` | The evaluator owns the value of a literal. |
| Blank nodes as terms | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Boundary | `Term::Constant` | The adapter decides how far the name of a blank node reaches. |
| Refusal of a rule with a head variable that the body does not bind | [Restrictions on rule sets](https://docs.oxfordsemantic.tech/reasoning.html#restrictions-on-rule-sets) | 2026-12-28 | Represented | `Program::validate`; `src/ir/tests/safety.rs` | |
| `SKOLEM` table, used to make a new node from other values | [SKOLEM](https://docs.oxfordsemantic.tech/tuple-tables.html#skolem) | 2026-12-28 | Boundary | `Term::Skolem`; `src/ir/tests/skolem.rs` | There it is a body atom. Here it is a term that is only allowed in a head, so the adapter must rewrite the rule. A rule that also uses the new node in its body needs a helper rule. |
| `SKOLEM` table, used backwards to find the values that made a node | [SKOLEM](https://docs.oxfordsemantic.tech/tuple-tables.html#skolem) | 2026-12-28 | Not represented | none | `Term::Skolem` is refused in a body. An ordinary atom would hide from the checks which columns need a value. |
| Text form of rules, with prefix declarations | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Not represented | none | On purpose: this crate has no parser. An adapter reads the text. |

### `BIND` and `FILTER`

| Feature | Documentation | Read on | Status | Evidence | Note |
| --- | --- | --- | --- | --- | --- |
| `BIND` that gives a computed value to a new variable | [Bind atom](https://docs.oxfordsemantic.tech/reasoning.html#bind-atom) | 2026-12-28 | Represented | `Literal::Bind`, `BindExpr`; `src/ir/tests/safety.rs` | |
| `BIND` at any place in the body, whatever it depends on | [Bind atom](https://docs.oxfordsemantic.tech/reasoning.html#bind-atom) | 2026-12-28 | Boundary | `Literal::Bind`; `tests/aggregate_bind_scope.rs` | A `BIND` may come before the atoms that it needs, but not before another `BIND` or an aggregate that it needs. The adapter puts these in order. |
| `BIND` that compares, when the variable already has a value | [Bind atom](https://docs.oxfordsemantic.tech/reasoning.html#bind-atom) | 2026-12-28 | Boundary | `Literal::Bind`, `Literal::Filter`; `src/ir/tests/safety.rs` | The model refuses a second value for a variable. The adapter binds a new variable and adds a filter for equality. |
| `FILTER` that tests terms | [Filter atom](https://docs.oxfordsemantic.tech/reasoning.html#filter-atom) | 2026-12-28 | Represented | `Literal::Filter`, `BuiltinFilter`; `src/ir/tests/safety.rs` | |
| `FILTER` over calculated values, or with any expression as its condition | [Filter atom](https://docs.oxfordsemantic.tech/reasoning.html#filter-atom) | 2026-12-28 | Boundary | `BindExpr::Boolean`; `tests/filter_expression_normalization.rs` | The operands of a filter in a body are terms. The adapter first binds the whole condition, then filters on the result. |

### Negation

| Feature | Documentation | Read on | Status | Evidence | Note |
| --- | --- | --- | --- | --- | --- |
| `NOT` before one table atom | [Negation](https://docs.oxfordsemantic.tech/reasoning.html#negation) | 2026-12-28 | Represented | `Literal::Negative`; `src/ir/tests/safety.rs` | |
| `NOT` before several atoms | [Negation](https://docs.oxfordsemantic.tech/reasoning.html#negation) | 2026-12-28 | Boundary | `Literal::Negative`; `tests/scoped_negation.rs` | The adapter moves the atoms to a helper rule and negates its head. |
| `NOT EXISTS` with variables of its own | [Negation](https://docs.oxfordsemantic.tech/reasoning.html#negation) | 2026-12-28 | Boundary | `Literal::Negative`; `tests/scoped_negation.rs` | As above. The variables stay inside the helper rule, so the same name outside is another variable. |
| `FILTER` and `BIND` inside a negation | [Negation](https://docs.oxfordsemantic.tech/reasoning.html#negation) | 2026-12-28 | Boundary | `Literal::Filter`, `Literal::Bind` | They go to the helper rule. That rule must bind each variable that they use. |

### Aggregates

| Feature | Documentation | Read on | Status | Evidence | Note |
| --- | --- | --- | --- | --- | --- |
| Groups by one or more variables | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateGrouping::Keys`; `tests/aggregate_groups.rs` | |
| No group variables: one group for everything | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateGrouping::Global`, `EmptyGroupPolicy`; `tests/aggregate_group_boundaries.rs` | The adapter must say what happens when nothing matches. |
| Several results for one group, or none | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateBody`; `tests/aggregate_groups.rs` | Without results, the aggregate only gives the groups. |
| Other variables stay inside the aggregate | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateBody`; `src/ir/tests/aggregates.rs` | |
| `FILTER` and `BIND` inside an aggregate | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateBody::inner_body`; `src/ir/tests/aggregate_inner.rs` | |
| Expression as the input of an aggregate function | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateComputation::Fold`; `tests/keyed_aggregate.rs` | |
| `DISTINCT` in each aggregate function | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `AggregateMultiplicity::Distinct`; `tests/aggregate_multiplicity.rs` | |
| `STABLE` and `RELAXED` order of the input | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateMode::Stable`, `AggregateMode::Relaxed`; `tests/aggregate_contracts.rs` | The model has no default. The adapter must fill in the default for rules, `STABLE`. |
| `COUNT` of one expression | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `AggregateFunction::Count`; `tests/aggregate_multiplicity.rs` | |
| `COUNT(*)` | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `AggregateComputation::CountRows`; `tests/aggregate_contracts.rs` | |
| `COUNT` of several expressions together | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `AggregateComputation::CountTuple`; `tests/aggregate_contracts.rs` | |
| `SUM` | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `AggregateFunction::Sum`; `tests/aggregate_multiplicity.rs` | |
| `MUL`, the product | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `AggregateFunction::Product`; `tests/aggregate_multiplicity.rs` | |
| `AVG` | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `AggregateFunction::Avg`; `tests/aggregate_multiplicity.rs` | |
| `MIN`, `MAX` | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `AggregateFunction::Min`, `AggregateFunction::Max`; `tests/aggregate_multiplicity.rs` | |
| `COUNT_MIN`, `COUNT_MAX` | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `AggregateFunction::CountMin`, `AggregateFunction::CountMax`; `tests/aggregate_extrema.rs` | |
| `MIN_ARGMIN`, `MAX_ARGMIN`, `MIN_ARGMAX`, `MAX_ARGMAX` | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `KeyedAggregateFunction::MinArgMin`, `KeyedAggregateFunction::MaxArgMin`, `KeyedAggregateFunction::MinArgMax`, `KeyedAggregateFunction::MaxArgMax`; `tests/keyed_aggregate.rs` | |

### Order of rules, equality and constraints

| Feature | Documentation | Read on | Status | Evidence | Note |
| --- | --- | --- | --- | --- | --- |
| Refusal of a cycle through negation or an aggregate | [Restrictions on rule sets](https://docs.oxfordsemantic.tech/reasoning.html#restrictions-on-rule-sets) | 2026-12-28 | Represented | `Program::stratify`; `tests/stratification_conformance.rs` | |
| Dependencies compared by triple pattern, not by predicate name | [Restrictions on rule sets](https://docs.oxfordsemantic.tech/reasoning.html#restrictions-on-rule-sets) | 2026-12-28 | Boundary | `Program::stratify`; `tests/tuple_dependencies.rs` | The model also compares complete patterns, but only a head with a body. As we read the page, its graph also links two body atoms that can match the same triple. So it may refuse a program that this model accepts. |
| Equality off: `owl:sameAs` is an ordinary property | [Equality option](https://docs.oxfordsemantic.tech/data-stores.html#equality) | 2026-12-28 | Represented | `EqualityMode::Default`; `src/ir/tests/equality_mode.rs` | |
| `owl:sameAs` as equality, without unique names (`noUNA`) | [Equality option](https://docs.oxfordsemantic.tech/data-stores.html#equality) | 2026-12-28 | Represented | `EqualityMode::SameAs`; `tests/equality_termination.rs` | The model checks the rules for this mode. The evaluator decides how equality is worked out. |
| `owl:sameAs` as equality, with unique names (`UNA`) | [Equality option](https://docs.oxfordsemantic.tech/data-stores.html#equality) | 2026-12-28 | Not represented | none | `EqualityMode` has no such mode. |
| Refusal of negation and aggregates when equality is on | [Equality option](https://docs.oxfordsemantic.tech/data-stores.html#equality) | 2026-12-28 | Represented | `EqualityMode::SameAs`; `src/ir/tests/equality_mode.rs` | |
| Contradictions from equality: resources that are equal and also different, or two different literals that become equal | [Equality](https://docs.oxfordsemantic.tech/reasoning.html#equality) | 2026-12-28 | Boundary | `Atom`; `EqualityMode::SameAs` | The case of literals is on the page of the [equality option](https://docs.oxfordsemantic.tech/data-stores.html#equality). Rules can hold `owl:sameAs`, `owl:differentFrom` and `owl:Nothing` in ordinary atoms. Finding the contradiction is up to the evaluator. |
| Constraint: a commit fails while the default graph has a member of `rdfox:ConstraintViolation` | [Constraining content](https://docs.oxfordsemantic.tech/transactions.html#constraining-data-store-content) | 2026-12-28 | Boundary | `Atom` | The head is an ordinary atom. Refusing the commit is up to the evaluator. `RuleHead::Falsum` is something else, see below. |

### Operators and tests

| Feature | Documentation | Read on | Status | Evidence | Note |
| --- | --- | --- | --- | --- | --- |
| `=`, `!=`, `<`, `<=`, `>`, `>=` | [Operators](https://docs.oxfordsemantic.tech/querying.html#operators) | 2026-12-28 | Represented | `BuiltinFilter::Eq`, `BuiltinFilter::Ne`, `BuiltinFilter::Lt`, `BuiltinFilter::Le`, `BuiltinFilter::Gt`, `BuiltinFilter::Ge`; `tests/operator_coverage.rs` | |
| `=` and `!=` between values of different types; partial order of dates, times and durations | [Operators](https://docs.oxfordsemantic.tech/querying.html#operators) | 2026-12-28 | Boundary | `BuiltinFilter::Eq`, `BuiltinFilter::Lt` | The operators are there. The evaluator owns the comparison of values. |
| Logical and, or, not | [Operators](https://docs.oxfordsemantic.tech/querying.html#operators) | 2026-12-28 | Represented | `BuiltinFilter::And`, `BuiltinFilter::Or`, `BuiltinFilter::Not`; `tests/operator_coverage.rs` | |
| `IN`, `NOT IN` | [Built-in functions](https://docs.oxfordsemantic.tech/querying.html#built-in-functions) | 2026-12-28 | Represented | `BuiltinFilter::In`, `BuiltinFilter::NotIn`; `tests/membership_filter.rs` | Part of the SPARQL 1.1 operators that the page includes. |
| `+`, `-`, `*`, `/`, and `+` or `-` before one value | [Operators](https://docs.oxfordsemantic.tech/querying.html#operators) | 2026-12-28 | Represented | `BindExpr::Add`, `BindExpr::Sub`, `BindExpr::Mul`, `BindExpr::Div`, `BindExpr::Neg`, `BindExpr::Pos`; `tests/arithmetic_operators.rs` | |
| `+` and `-` with dates, times and durations | [Operators](https://docs.oxfordsemantic.tech/querying.html#operators) | 2026-12-28 | Boundary | `BindExpr::Add`, `BindExpr::Sub`, `BindExpr::Neg`, `BindExpr::Pos` | The operators are there. The evaluator decides which types it accepts. |
| `idiv`, `mod` | [Operators](https://docs.oxfordsemantic.tech/querying.html#operators) | 2026-12-28 | Represented | `BindExpr::IntegerDiv`, `BindExpr::Mod`; `tests/arithmetic_operators.rs` | |
| `sameTerm` | [Functions on terms](https://docs.oxfordsemantic.tech/querying.html#functions-on-terms) | 2026-12-28 | Represented | `BuiltinFilter::SameTerm`; `tests/term_identity.rs` | |
| `BOUND` on any expression | [Functions on terms](https://docs.oxfordsemantic.tech/querying.html#functions-on-terms) | 2026-12-28 | Represented | `BuiltinFilter::Bound`; `tests/expression_definedness.rs` | |
| `isIRI`, `isURI`, `isBlank`, `isLiteral` | [Functions on terms](https://docs.oxfordsemantic.tech/querying.html#functions-on-terms) | 2026-12-28 | Represented | `BuiltinFilter::IsIri`, `BuiltinFilter::IsBlank`, `BuiltinFilter::IsLiteral`; `tests/operator_coverage.rs` | `isURI` is `IsIri`. |
| `isNumeric`, `isInteger`, `isDecimal` | [Functions on terms](https://docs.oxfordsemantic.tech/querying.html#functions-on-terms) | 2026-12-28 | Represented | `BuiltinFilter::IsNumeric`, `BuiltinFilter::IsInteger`, `BuiltinFilter::IsDecimal`; `tests/numeric_term_predicates.rs` | |
| `IF`, `COALESCE` | [Mathematical functions](https://docs.oxfordsemantic.tech/querying.html#mathematical-functions) | 2026-12-28 | Represented | `BindExpr::If`, `BindExpr::Coalesce`; `tests/conditional_expression.rs`, `tests/coalesce_expression.rs` | |
| The result of a test as a value | [Grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) | 2026-12-28 | Represented | `BindExpr::Boolean`; `tests/boolean_binding.rs` | |
| Functions called by IRI (`fn:`, `math:`) or by short name | [Built-in functions](https://docs.oxfordsemantic.tech/querying.html#built-in-functions) | 2026-12-28 | Boundary | `BindExpr` | The model keeps the operation, not its name. The adapter maps both names to one variant. |

### Functions on terms and text

| Feature | Documentation | Read on | Status | Evidence | Note |
| --- | --- | --- | --- | --- | --- |
| `STR` | [Functions on terms](https://docs.oxfordsemantic.tech/querying.html#functions-on-terms) | 2026-12-28 | Represented | `BindExpr::Str`; `tests/operator_coverage.rs` | |
| `STREX`, text of any term | [Functions on terms](https://docs.oxfordsemantic.tech/querying.html#functions-on-terms) | 2026-12-28 | Represented | `BindExpr::TermString`; `tests/term_string_conversions.rs` | |
| `LANG` | [Functions on terms](https://docs.oxfordsemantic.tech/querying.html#functions-on-terms) | 2026-12-28 | Represented | `BindExpr::Lang`; `tests/operator_coverage.rs` | |
| `DATATYPE` | [Functions on terms](https://docs.oxfordsemantic.tech/querying.html#functions-on-terms) | 2026-12-28 | Represented | `BindExpr::Datatype`; `tests/datatype_binding.rs` | |
| `STRDT`, `STRLANG` | [Functions on terms](https://docs.oxfordsemantic.tech/querying.html#functions-on-terms) | 2026-12-28 | Represented | `BindExpr::StrDt`, `BindExpr::StrLang`; `tests/literal_construction.rs` | |
| `IRI`, `URI`, with an optional base | [Functions on terms](https://docs.oxfordsemantic.tech/querying.html#functions-on-terms) | 2026-12-28 | Represented | `BindExpr::Iri`, `BindExpr::IriWithBase`; `tests/explicit_iri_base.rs` | |
| Conversion to `xsd:string`, `boolean`, `integer`, `decimal`, `float`, `double`, `dateTime` | [Constructor functions](https://docs.oxfordsemantic.tech/querying.html#constructor-functions) | 2026-12-28 | Represented | `BindExpr::CastString`, `BindExpr::CastBoolean`, `BindExpr::CastInteger`, `BindExpr::CastDecimal`, `BindExpr::CastFloat`, `BindExpr::CastDouble`, `BindExpr::CastDateTime`; `tests/datatype_cast_targets.rs` | The page lists no conversion to a type derived from `xsd:integer`, such as `xsd:int`. The model has none either. |
| Conversion to `xsd:anyURI` and the other date, time and duration types | [Constructor functions](https://docs.oxfordsemantic.tech/querying.html#constructor-functions) | 2026-12-28 | Represented | `BindExpr::CastAnyUri`, `BindExpr::CastDate`, `BindExpr::CastTime`, `BindExpr::CastDuration`; `tests/datatype_cast_targets.rs` | Twelve types, one variant for each. |
| `STRLEN`, `UCASE`, `LCASE` | [IRI and string functions](https://docs.oxfordsemantic.tech/querying.html#iri-and-string-functions) | 2026-12-28 | Represented | `BindExpr::StrLen`, `BindExpr::UCase`, `BindExpr::LCase`; `tests/operator_coverage.rs` | |
| `CONCAT` | [IRI and string functions](https://docs.oxfordsemantic.tech/querying.html#iri-and-string-functions) | 2026-12-28 | Represented | `BindExpr::Concat`; `tests/operator_coverage.rs` | |
| `SUBSTR` | [IRI and string functions](https://docs.oxfordsemantic.tech/querying.html#iri-and-string-functions) | 2026-12-28 | Represented | `BindExpr::SubStr`; `tests/operator_coverage.rs` | |
| `STRBEFORE`, `STRAFTER` | [IRI and string functions](https://docs.oxfordsemantic.tech/querying.html#iri-and-string-functions) | 2026-12-28 | Represented | `BindExpr::StrBefore`, `BindExpr::StrAfter`; `tests/operator_coverage.rs` | |
| `STRSTARTS`, `STRENDS`, `CONTAINS` | [IRI and string functions](https://docs.oxfordsemantic.tech/querying.html#iri-and-string-functions) | 2026-12-28 | Represented | `BuiltinFilter::StrStarts`, `BuiltinFilter::StrEnds`, `BuiltinFilter::Contains`; `tests/operator_coverage.rs` | |
| `REGEX` | [IRI and string functions](https://docs.oxfordsemantic.tech/querying.html#iri-and-string-functions) | 2026-12-28 | Represented | `BuiltinFilter::RegexMatch`; `tests/operator_coverage.rs` | The evaluator owns the pattern language. |
| `REPLACE` | [IRI and string functions](https://docs.oxfordsemantic.tech/querying.html#iri-and-string-functions) | 2026-12-28 | Represented | `BindExpr::Replace`; `tests/operator_coverage.rs` | The evaluator owns the pattern language. |
| `langMatches` | [IRI and string functions](https://docs.oxfordsemantic.tech/querying.html#iri-and-string-functions) | 2026-12-28 | Represented | `BuiltinFilter::LangMatches`; `tests/operator_coverage.rs` | |
| `ENCODE_FOR_URI` | [IRI and string functions](https://docs.oxfordsemantic.tech/querying.html#iri-and-string-functions) | 2026-12-28 | Represented | `BindExpr::EncodeForUri`; `tests/operator_coverage.rs` | |
| `IRI_TO_URI`, `ESCAPE_HTML_URI` | [IRI and string functions](https://docs.oxfordsemantic.tech/querying.html#iri-and-string-functions) | 2026-12-28 | Represented | `BindExpr::IriToUri`, `BindExpr::EscapeHtmlUri`; `tests/term_string_conversions.rs` | |
| `MD5`, `SHA1`, `SHA256`, `SHA384`, `SHA512` | [Hash functions](https://docs.oxfordsemantic.tech/querying.html#hash-functions) | 2026-12-28 | Represented | `BindExpr::Md5`, `BindExpr::Sha1`, `BindExpr::Sha256`, `BindExpr::Sha384`, `BindExpr::Sha512`; `tests/operator_coverage.rs` | |
| `SEMSIM`, how alike two texts are | [IRI and string functions](https://docs.oxfordsemantic.tech/querying.html#iri-and-string-functions) | 2026-12-28 | Represented | `BindExpr::SemanticSimilarity`; `tests/semantic_similarity.rs` | The evaluator chooses the model that gives the score. |

### Numbers, dates and places

| Feature | Documentation | Read on | Status | Evidence | Note |
| --- | --- | --- | --- | --- | --- |
| `ABS`, `CEIL`, `FLOOR`, `ROUND` | [Mathematical functions](https://docs.oxfordsemantic.tech/querying.html#mathematical-functions) | 2026-12-28 | Represented | `BindExpr::Abs`, `BindExpr::Ceil`, `BindExpr::Floor`, `BindExpr::Round`; `tests/operator_coverage.rs` | |
| `MINFN`, `MAXFN`, the smallest and largest argument | [Mathematical functions](https://docs.oxfordsemantic.tech/querying.html#mathematical-functions) | 2026-12-28 | Represented | `BindExpr::MinFn`, `BindExpr::MaxFn`; `tests/mathematical_functions.rs` | |
| Roots, powers, logarithms, trigonometric, hyperbolic, error and gamma functions, `PI` | [Mathematical functions](https://docs.oxfordsemantic.tech/querying.html#mathematical-functions) | 2026-12-28 | Represented | `BindExpr::Sqrt`, `BindExpr::Pow`, `BindExpr::Log`, `BindExpr::Atan2`, `BindExpr::Tanh`, `BindExpr::Erf`, `BindExpr::Lgamma`, `BindExpr::Pi`; `tests/mathematical_functions.rs` | One variant for each function on the page. |
| `YEAR`, `MONTH`, `DAY`, `HOURS`, `MINUTES`, `SECONDS` | [Date and time functions](https://docs.oxfordsemantic.tech/querying.html#date-and-time-functions) | 2026-12-28 | Represented | `BindExpr::Year`, `BindExpr::Month`, `BindExpr::Day`, `BindExpr::Hours`, `BindExpr::Minutes`, `BindExpr::Seconds`; `tests/operator_coverage.rs` | The evaluator decides which date and time types it accepts. |
| `TIMEZONE`, `TZ` | [Date and time functions](https://docs.oxfordsemantic.tech/querying.html#date-and-time-functions) | 2026-12-28 | Represented | `BindExpr::Timezone`, `BindExpr::Tz`; `tests/operator_coverage.rs` | |
| `YEARS`, `MONTHS`, `DAYS`, `DURATION_MONTHS`, `DURATION_SECONDS` | [Date and time functions](https://docs.oxfordsemantic.tech/querying.html#date-and-time-functions) | 2026-12-28 | Represented | `BindExpr::Years`, `BindExpr::Months`, `BindExpr::Days`, `BindExpr::DurationMonths`, `BindExpr::DurationSeconds`; `tests/temporal_accessors.rs` | |
| `DAY_OF_THE_WEEK` | [Date and time functions](https://docs.oxfordsemantic.tech/querying.html#date-and-time-functions) | 2026-12-28 | Represented | `BindExpr::DayOfWeek`; `tests/temporal_accessors.rs` | |
| `TIME_ON_TIMELINE` | [Date and time functions](https://docs.oxfordsemantic.tech/querying.html#date-and-time-functions) | 2026-12-28 | Represented | `BindExpr::TimeOnTimeline`; `tests/temporal_accessors.rs` | |
| `TO_TIMEZONE` | [Date and time functions](https://docs.oxfordsemantic.tech/querying.html#date-and-time-functions) | 2026-12-28 | Represented | `BindExpr::ToTimezone`, `TimezoneAdjustment`; `tests/timezone_adjustment.rs` | |
| `DATE_TIME`, `DATE`, `TIME`, `DURATION`, `G_YEAR` and the other functions that build a value from its parts | [Constructor functions](https://docs.oxfordsemantic.tech/querying.html#constructor-functions) | 2026-12-28 | Represented | `BindExpr::ConstructTemporal`, `TemporalConstructor`; `tests/temporal_components.rs` | Twelve functions, one variant for each. |
| `GEODIST` | [Geospatial functions](https://docs.oxfordsemantic.tech/querying.html#geospatial-functions) | 2026-12-28 | Represented | `BindExpr::GeoDistance`; `tests/geographic_distance.rs` | |

### Rules from other languages

| Feature | Documentation | Read on | Status | Evidence | Note |
| --- | --- | --- | --- | --- | --- |
| OWL 2 axioms, translated to rules as far as possible | [OWL 2 support](https://docs.oxfordsemantic.tech/reasoning.html#owl-2-support-in-rdfox) | 2026-12-28 | Not represented | none | A translation belongs in an adapter. Its result can be a `Program`. |
| SWRL rules, with optional negation | [SWRL support](https://docs.oxfordsemantic.tech/reasoning.html#swrl-support-in-rdfox) | 2026-12-28 | Not represented | none | As above. |
<!-- rdfox-inventory:end -->

## Unclear in the documentation

The pages do not agree on whether rules may use these. They are not in the summary. The status only
says what this crate can hold.

<!-- rdfox-unclear:start -->
| Feature | Documentation | Read on | Status | Evidence | Note |
| --- | --- | --- | --- | --- | --- |
| `STDDEV_POP`, `STDDEV_SAMP`, `VAR_POP`, `VAR_SAMP` | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateFunction::StdDevPop`, `AggregateFunction::StdDevSamp`, `AggregateFunction::VarPop`, `AggregateFunction::VarSamp`; `tests/aggregate_contracts.rs` | The text about aggregates in rules leaves out four functions, and these are not among them. The [grammar](https://docs.oxfordsemantic.tech/reasoning.html#grammar) does not list them. |
| `MODE` | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateFunction::Mode`; `tests/aggregate_contracts.rs` | The same. |
| `PERCENTILE_CONT`, `PERCENTILE_DISC` | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateComputation::Percentile`; `tests/aggregate_contracts.rs` | The same. |
| `BNODE` without an argument | [Bind atom](https://docs.oxfordsemantic.tech/reasoning.html#bind-atom) | 2026-12-28 | Represented | `BindExpr::FreshBNode`; `tests/volatile_functions.rs` | The text about `BIND` refuses functions whose value does not follow from their arguments. The [list of refused functions](https://docs.oxfordsemantic.tech/querying.html#built-in-functions) does not name `BNODE`. |
| `AGENT`, the name of the user | [AGENT](https://docs.oxfordsemantic.tech/querying.html#the-agent-function) | 2026-12-28 | Not represented | none | The list of refused functions does not name it. The text about the [commit procedure](https://docs.oxfordsemantic.tech/transactions.html#commit-procedure-experimental) says that rules do not support it, under its old name `ROLE`. |
<!-- rdfox-unclear:end -->

## Only in queries

The documentation describes these for queries, not for rules. They are not in the summary. An
adapter for RDFox rules must not produce them, also when this crate can hold them.

<!-- rdfox-queries:start -->
| Feature | Documentation | Read on | Status | Evidence | Note |
| --- | --- | --- | --- | --- | --- |
| `NOW` | [Built-in functions](https://docs.oxfordsemantic.tech/querying.html#built-in-functions) | 2026-12-28 | Represented | `BindExpr::Now`; `tests/clock_termination.rs` | Refused in rules. |
| `RAND` | [Built-in functions](https://docs.oxfordsemantic.tech/querying.html#built-in-functions) | 2026-12-28 | Represented | `BindExpr::Rand`; `tests/volatile_functions.rs` | Refused in rules. |
| `UUID`, `STRUUID` | [Built-in functions](https://docs.oxfordsemantic.tech/querying.html#built-in-functions) | 2026-12-28 | Represented | `BindExpr::Uuid`, `BindExpr::StrUuid`; `tests/volatile_functions.rs` | Refused in rules. |
| `SAMPLE` | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateFunction::Sample`; `tests/ordered_aggregates.rs` | Refused in rules. |
| `GROUP_CONCAT` | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `AggregateComputation::GroupConcat`; `tests/ordered_aggregates.rs` | Refused in rules. |
| `SAMPLE_ARGMIN`, `SAMPLE_ARGMAX` | [Aggregate](https://docs.oxfordsemantic.tech/reasoning.html#aggregate) | 2026-12-28 | Represented | `KeyedAggregateFunction::SampleArgMin`, `KeyedAggregateFunction::SampleArgMax`; `tests/ordered_aggregates.rs` | Refused in rules. |
| Test whether a fact was given or derived | [Explicit and derived facts](https://docs.oxfordsemantic.tech/querying.html#distinguishing-explicit-and-derived-facts-in-queries) | 2026-12-28 | Not represented | none | Described as an extension of SPARQL. The grammar of rules does not have it. |
| `SHACL` tables | [SHACL](https://docs.oxfordsemantic.tech/tuple-tables.html#shacl) | 2026-12-28 | Not represented | none | Not available in rules. |
| `DependencyGraph` tables | [DependencyGraph](https://docs.oxfordsemantic.tech/tuple-tables.html#dependencygraph) | 2026-12-28 | Not represented | none | Not available in rules. |
| Semantic index tables | [Semantic index](https://docs.oxfordsemantic.tech/tuple-tables.html#semantic-index-tuple-tables) | 2026-12-28 | Not represented | none | Not available in rules. |
<!-- rdfox-queries:end -->

## Only in this crate

This crate also holds features that we did not find in the documentation of RDFox rules on
2026-12-28. An adapter that writes RDFox rules has to refuse or rewrite them.

<!-- rdfox-extra:start -->
| Feature | Evidence | Note |
| --- | --- | --- |
| Triple terms (RDF 1.2) | `Term::TripleTerm`; `tests/three_slot_triple_terms.rs` | The grammar of terms does not have them. |
| Functions on triple terms | `BindExpr::TripleTermFunction`, `BuiltinFilter::IsTriple`; `tests/triple_term_functions.rs` | Not in the lists of functions. |
| Literals with a base direction (RDF 1.2) | `BindExpr::LangDir`, `BindExpr::StrLangDir`, `BuiltinFilter::HasLang`, `BuiltinFilter::HasLangDir`; `tests/directional_literals.rs` | Not in the lists of functions. |
| Head that is always false | `RuleHead::Falsum`; `tests/rule_heads.rs` | The grammar has only table atoms in a head. It uses classes for this purpose, see the rows on contradictions and constraints. |
| Head with alternatives | `RuleHead::Disjunction`; `tests/rule_heads.rs` | The page about OWL 2 says that rules do not have this. |
| Head with new unknown nodes | `RuleHead::Existential`; `tests/rule_heads.rs` | The grammar does not have it. `SKOLEM` makes a node from named values. |
| Negation inside an aggregate | `AggregateBody::inner_body`; `src/ir/tests/aggregate_inner.rs` | The grammar allows only atoms, `FILTER` and `BIND` there. |
| `BNODE` with a text argument | `BindExpr::BNode`; `tests/seeded_blank_nodes.rs` | The page about functions leaves out this form. |
| Check that new values cannot go on without an end | `TerminationCriterion`; `tests/weak_acyclicity.rs` | The documentation warns that such rules do not stop. It describes no check. |
| Digest that identifies a program | `Program::digest`; `tests/digest_golden.rs` | A service of this crate, not a feature of rules. |
<!-- rdfox-extra:end -->

## Outside this comparison

Some features of a rule engine are not part of a rule, so they have no row: keeping results up to
date when facts or rules change, explanations of results, and the commit procedure. This crate
holds rules only.
