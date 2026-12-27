---
title: RDFox coverage
permalink: /rdfox-coverage/
nav_order: 12
---
# RDFox Datalog coverage

This inventory compares this crate's structural IR with the Datalog rule language of
[RDFox](https://docs.oxfordsemantic.tech/reasoning.html) (Oxford Semantic Technologies, public
documentation: *Reasoning in RDFox*, rule language, built-in functions and equality chapters).
It records which RDFox language capabilities the IR can **represent**; this crate never parses
RDFox syntax and never evaluates rules.

Status values:

- **Represented** — a dedicated IR type or variant carries the feature, with a test.
- **Boundary** — expressible in the IR, but the evaluator or a source-language adapter decides the
  RDFox-specific behaviour (normalization, storage binding, value semantics).
- **Not represented** — no IR construct; these rows are candidate implementation slices.

The denominator is a curated, unweighted list of RDFox language features, not an exhaustive
certification. Grouped rows (for example the hash functions) count once.

<!-- rdfox-summary:start -->
## Summary

| Represented | Boundary | Not represented | Total | Represented share |
| ---: | ---: | ---: | ---: | ---: |
| 79 | 9 | 10 | 98 | 80.6% |
<!-- rdfox-summary:end -->

`python3 scripts/test_rdfox_coverage.py` recomputes the summary from the table below and fails
when they differ.

## Inventory

<!-- rdfox-inventory:start -->
| RDFox feature | Status | Evidence | Note |
| --- | --- | --- | --- |
| Rule `H :- B1, ..., Bn .` | Represented | `Rule`, `Program` (`src/ir/rule.rs`, `src/ir/program.rs`); `tests/serde_programs.rs` | Structural form only. |
| Rule text syntax (`PREFIX`, `@prefix`, `BASE`, comments) | Not represented | none | No parser; adapters map text to the IR. |
| Atom `pred(t1, ..., tn)` | Represented | `Atom` (`src/ir/atom.rs`); `tests/tuple_dependencies.rs` | |
| Triple pattern atom `[?s, ?p, ?o]` | Boundary | `Atom` with arity 3; `tests/three_slot_triple_terms.rs` | Adapter chooses the predicate symbol for the default graph. |
| Named-graph atom `[?s, ?p, ?o] :g` / `GRAPH` | Boundary | `Atom` with arity 4 | No dedicated graph slot; graph is an ordinary term position. |
| Named tuple tables (`TT(?x, ?y)`) | Boundary | `PredicateSymbol` (`src/ir/symbols.rs`) | Tuple-table binding is an evaluator concern. |
| Data-source tuple tables (CSV, SQL, Solr) | Not represented | none | No source-binding or parameter metadata. |
| Built-in tuple tables (`rdfox:SKOLEM` style, statistics tables) | Not represented | none | |
| Variables and constants (IRIs, literals) | Represented | `Term::Variable`, `Term::Constant` (`src/ir/term.rs`); `tests/term_identity.rs` | Literal value spaces are evaluator-owned. |
| Blank nodes in rules | Boundary | `Term::Constant`; `tests/seeded_blank_nodes.rs` | Scoping of authored blank nodes is adapter-owned. |
| RDF-star triple terms `<< s p o >>` | Represented | `Term::TripleTerm` (`src/ir/term.rs`); `tests/three_slot_triple_terms.rs` | |
| Triple-term functions (`TRIPLE`, `SUBJECT`, `PREDICATE`, `OBJECT`, `isTRIPLE`) | Represented | `BindExpr::TripleTermFunction`, `TripleTermFunction` (`src/ir/triple_function.rs`), `BuiltinFilter::IsTriple`; `tests/triple_term_functions.rs` | SPARQL 1.2 semantics; not in RDFox's documented function list (checked 2026-12-18). |
| `SKOLEM(...)` value invention | Represented | `Term::Skolem` (`src/ir/term.rs`); `tests/skolem_argument_decoding.rs` | Termination checked by `src/termination`. |
| Conjunctive heads `H1, H2 :- B` | Represented | `RuleHead::Conjunction`, `HeadConjunction`; `tests/rule_heads.rs` | |
| Constraint rules (head `FALSE` / `owl:Nothing`) | Represented | `RuleHead::Falsum`, `HeadForm::Inconsistency`; `tests/rule_heads.rs` | |
| Negation-as-failure `NOT atom` | Represented | `Literal::Negative` (`src/ir/literal.rs`); `tests/scoped_negation.rs` | |
| `NOT EXISTS ?v IN (conjunction)` / `NOT (conjunction)` | Boundary | auxiliary-rule normalization; `tests/scoped_negation.rs` (`correlated_conjunction_closes_its_witness_relation_before_negation`) | Adapter introduces a witness relation; no scoped-negation literal. |
| Stratification check (no recursion through NOT/AGGREGATE) | Represented | `stratify` module, `StratificationError`; `tests/stratification_conformance.rs` | |
| `AGGREGATE(body ON ?g BIND f(...) AS ?x)` | Represented | `Literal::Aggregate`, `AggregateBody` (`src/ir/aggregate/body.rs`); `tests/aggregate_groups.rs` | |
| Global aggregation (no `ON`) | Represented | `AggregateGrouping::Global`, `EmptyGroupPolicy`; `tests/aggregate_group_boundaries.rs` | |
| Multiple `BIND` per aggregate | Represented | `AggregateBody::bindings`; `tests/aggregate_bind_scope.rs` | |
| `COUNT(?x)` / `COUNT(DISTINCT ?x)` | Represented | `AggregateFunction::Count`, `Aggregator::CountAll`/`CountDistinct`; `tests/aggregate_multiplicity.rs` | |
| `COUNT(*)` | Represented | `AggregateComputation::CountRows`; `tests/parameterized_aggregate_composition.rs` | |
| `COUNT(?x, ?y)` multi-argument | Represented | `AggregateComputation::CountTuple`, `CountTuple`; `tests/parameterized_aggregate_composition.rs` | |
| `SUM` | Represented | `AggregateFunction::Sum`; `tests/aggregate_contracts.rs` | |
| `MIN` / `MAX` | Represented | `AggregateFunction::Min`/`Max`; `tests/aggregate_extrema.rs` | |
| `AVG` | Represented | `AggregateFunction::Avg`; `tests/aggregate_contracts.rs` | |
| `SAMPLE` | Represented | `AggregateFunction::Sample`; `tests/ordered_aggregates.rs` | |
| `GROUP_CONCAT(... ; SEPARATOR=)` | Represented | `AggregateComputation::GroupConcat`; `tests/ordered_aggregates.rs` | |
| `PRODUCT` | Represented | `AggregateFunction::Product`; `tests/mathematical_aggregate_computation.rs` | |
| `COUNT_MIN` / `COUNT_MAX` | Represented | `AggregateFunction::CountMin`/`CountMax`; `tests/aggregate_extrema.rs` | |
| Statistics (`STDDEV`, `VARIANCE`, pop/samp) | Represented | `AggregateFunction::StdDevPop`..`VarSamp`; `tests/mathematical_aggregate_computation.rs` | |
| `MODE` | Represented | `AggregateFunction::Mode`; `tests/ordered_aggregates.rs` | |
| Percentiles (continuous/discrete) | Represented | `AggregateComputation::Percentile`, `PercentileFunction`; `tests/parameterized_aggregate_composition.rs` | |
| Arg-extrema (`MINARGMIN`, `MAXARGMAX`, `SAMPLEARGMIN`, ...) | Represented | `KeyedAggregateFunction` (`src/ir/keyed_aggregate.rs`); `tests/keyed_aggregate.rs` | |
| Stable vs relaxed aggregate contract | Represented | `AggregateMode`; `tests/aggregate_contracts.rs` | |
| `BIND(expr AS ?v)` | Represented | `Literal::Bind`, `BindExpr` (`src/ir/bind/expr.rs`); `tests/forward_binding_termination.rs` | |
| `FILTER(expr)` | Represented | `Literal::Filter`, `BuiltinFilter` (`src/ir/filter.rs`); `tests/filter_expression_normalization.rs` | |
| Comparisons `= != < <= > >=` | Represented | `BuiltinFilter::Eq`..`Ge`; `tests/operator_coverage.rs` | |
| Boolean `&&`, `||`, `!` | Represented | `BuiltinFilter::And`/`Or`/`Not`; `tests/boolean_binding.rs` | |
| `IN` / `NOT IN` | Represented | `BuiltinFilter::In`/`NotIn` (`src/ir/filter.rs`); `tests/membership_filter.rs` | SPARQL 1.1 semantics; evaluator owns value equality. |
| `sameTerm` | Represented | `BuiltinFilter::SameTerm`; `tests/operator_coverage.rs` | |
| `BOUND` | Represented | `BuiltinFilter::Bound`; `tests/expression_definedness.rs` | |
| `isIRI` / `isURI`, `isBlank`, `isLiteral` | Represented | `BuiltinFilter::IsIri`/`IsBlank`/`IsLiteral`; `tests/operator_coverage.rs` | `isURI` maps to `IsIri`. |
| `isNumeric`, integer/decimal predicates | Represented | `BuiltinFilter::IsNumeric`/`IsInteger`/`IsDecimal`; `tests/numeric_term_predicates.rs` | |
| `REGEX(text, pattern, flags)` | Represented | `BuiltinFilter::RegexMatch`; `tests/operator_coverage.rs` | |
| `STRSTARTS`, `STRENDS`, `CONTAINS` | Represented | `BuiltinFilter::StrStarts`/`StrEnds`/`Contains`; `tests/operator_coverage.rs` | |
| `LANGMATCHES` | Represented | `BuiltinFilter::LangMatches`; `tests/operator_coverage.rs` | |
| `IF`, `COALESCE` | Represented | `BindExpr::If`, `BindExpr::Coalesce`; `tests/conditional_expression.rs`, `tests/coalesce_expression.rs` | |
| Boolean-valued `BIND` of a filter | Represented | `BindExpr::Boolean`; `tests/boolean_binding.rs` | |
| Arithmetic `+ - * /`, unary `-`/`+` | Represented | `BindExpr::Add`..`Div`, `Neg`, `Pos`; `tests/arithmetic_operators.rs` | |
| Integer division and modulo | Represented | `BindExpr::IntegerDiv`, `BindExpr::Mod`; `tests/arithmetic_operators.rs` | |
| `ABS`, `CEIL`, `FLOOR`, `ROUND` | Represented | `BindExpr::Abs`/`Ceil`/`Floor`/`Round`; `tests/operator_coverage.rs` | |
| Math library (`SQRT`, `EXP*`, `LOG*`, trigonometric, hyperbolic, `POW`, ...) | Represented | `BindExpr::Sqrt`..`Atan2`, `Pi`; `tests/mathematical_functions.rs` | |
| Variadic `MIN`/`MAX` functions | Represented | `BindExpr::MinFn`/`MaxFn`; `tests/mathematical_functions.rs` | |
| `RAND` | Represented | `BindExpr::Rand`; `tests/volatile_functions.rs` | Volatile; see termination checks. |
| `STR` | Represented | `BindExpr::Str`; `tests/term_string_conversions.rs` | |
| `STRLEN`, `UCASE`, `LCASE` | Represented | `BindExpr::StrLen`/`UCase`/`LCase`; `tests/operator_coverage.rs` | |
| `CONCAT` | Represented | `BindExpr::Concat`; `tests/operator_coverage.rs` | |
| `SUBSTR` | Represented | `BindExpr::SubStr`; `tests/operator_coverage.rs` | |
| `STRBEFORE`, `STRAFTER` | Represented | `BindExpr::StrBefore`/`StrAfter`; `tests/operator_coverage.rs` | |
| `REPLACE` | Represented | `BindExpr::Replace`; `tests/operator_coverage.rs` | |
| `ENCODE_FOR_URI` | Represented | `BindExpr::EncodeForUri`; `tests/operator_coverage.rs` | |
| `iri-to-uri`, `escape-html-uri` | Represented | `BindExpr::IriToUri`/`EscapeHtmlUri`; `tests/term_string_conversions.rs` | |
| Hashes `MD5`, `SHA1`, `SHA256`, `SHA384`, `SHA512` | Represented | `BindExpr::Md5`..`Sha512`; `tests/operator_coverage.rs` | |
| `LANG` | Represented | `BindExpr::Lang`; `tests/literal_construction.rs` | |
| `DATATYPE` | Represented | `BindExpr::Datatype`; `tests/datatype_binding.rs` | |
| `STRDT`, `STRLANG` | Represented | `BindExpr::StrDt`/`StrLang`; `tests/literal_construction.rs` | |
| `IRI` / `URI` (with base) | Represented | `BindExpr::Iri`, `BindExpr::IriWithBase`; `tests/explicit_iri_base.rs` | |
| `BNODE(...)` / `BNODE()` | Represented | `BindExpr::BNode`, `BindExpr::FreshBNode`; `tests/seeded_blank_nodes.rs` | |
| `UUID`, `STRUUID` | Represented | `BindExpr::Uuid`/`StrUuid`; `tests/volatile_functions.rs` | |
| `NOW` | Represented | `BindExpr::Now`; `tests/clock_termination.rs` | |
| Date/time accessors (`YEAR`..`SECONDS`, `TIMEZONE`, `TZ`) | Represented | `BindExpr::Year`..`Tz`; `tests/temporal_accessors.rs` | |
| Duration accessors and day of week | Represented | `BindExpr::Years`/`Months`/`Days`/`DurationMonths`/`DurationSeconds`/`DayOfWeek`; `tests/temporal_components.rs` | |
| Timeline position | Represented | `BindExpr::TimeOnTimeline`; `tests/temporal_components.rs` | |
| Timezone adjustment | Represented | `BindExpr::ToTimezone`, `TimezoneAdjustment`; `tests/timezone_adjustment.rs` | |
| Temporal constructors (`xsd:dateTime(...)`, durations, `g*` types) | Represented | `BindExpr::ConstructTemporal`, `TemporalConstructor`; `tests/temporal_components.rs` | |
| Casts to core XSD types (integer, decimal, double, float, string, boolean, dateTime) | Represented | `BindExpr::CastInteger`..`CastDateTime`; `tests/datatype_cast_targets.rs` | |
| Casts to temporal/anyURI XSD types | Represented | `BindExpr::CastDate`..`CastYearMonthDuration`, `CastAnyUri`; `tests/datetime_cast.rs` | |
| Casts to derived integer types (`xsd:int`, `xsd:long`, `xsd:short`, unsigned, ...) | Not represented | none | Only `CastInteger`. |
| SPARQL 1.2 `LANGDIR`, `STRLANGDIR` | Represented | `BindExpr::LangDir`/`StrLangDir`; `tests/directional_literals.rs` | |
| SPARQL 1.2 `hasLANG`, `hasLANGDIR` | Not represented | none | No variants of their own; `isLITERAL` and `DATATYPE` say the same. |
| Geographic distance | Represented | `BindExpr::GeoDistance`, `GeographicDistance`; `tests/geographic_distance.rs` | |
| Semantic similarity | Represented | `BindExpr::SemanticSimilarity`; `tests/semantic_similarity.rs` | |
| Equality off (no `owl:sameAs` reasoning) | Represented | `EqualityMode::Default`; `tests/equality_termination.rs` | |
| `owl:sameAs` rewriting equality | Represented | `EqualityMode::SameAs` (rejects negation/aggregation); `tests/equality_termination.rs` | |
| Unique-name-assumption equality mode (UNA, clash detection) | Not represented | none | `EqualityMode` has no UNA variant. |
| Equality rewriting vs chase variants | Boundary | `EqualityMode::SameAs` | Rewriting strategy is evaluator-owned. |
| OWL 2 RL axioms loaded as rules | Not represented | none | No axiom-to-rule translation here. |
| SWRL rule import | Not represented | none | |
| Rule-set dependency / stratum analysis | Represented | `stratify`, `scc` modules; `tests/predicate_schedule.rs`, `tests/rule_schedule.rs` | |
| Incremental rule addition/retraction | Boundary | `Program` (`src/ir/program.rs`) | Rule sets are values; maintenance (DRed/FBF) is evaluator-owned. |
| Explicit vs derived fact distinction | Boundary | none in IR | RDFox data-store property; the IR treats input facts uniformly. |
| Program digest / identity for change detection | Represented | `src/digest`; `tests/digest_golden.rs` | Supports incremental pipelines without parsing. |
| Termination of value invention (Skolem/BNODE recursion) | Represented | `TerminationCriterion`, weak acyclicity; `tests/weak_acyclicity.rs` | |
| Delete/insert rules (`DELETE ... INSERT` maintenance) | Not represented | none | RDFox update syntax is SPARQL, outside the rule IR. |
| Rule annotations / named rules | Not represented | none | |
| Optional head-variable binding to literal values only (`ON`-free `BIND` safety) | Boundary | head safety (`src/ir/head/safety.rs`); `tests/variable_analysis.rs` | Datatype admission is evaluator-owned. |
<!-- rdfox-inventory:end -->
