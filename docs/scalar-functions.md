---
title: Scalar functions and datatypes
permalink: /scalar-functions/
nav_order: 9
---
# Scalar functions and datatypes

## Boolean datatype conversion

`BindExpr::CastBoolean(operand)` records Boolean datatype conversion with its
own `BindingKind::CastBoolean` capability. It retains nested scalar context and
is distinct from `Boolean` predicate materialization and `If` effective Boolean
value. Testing a nonempty string and converting its lexical value to a Boolean
are different operations. The selected evaluator owns admissible source
datatypes, lexical validation and Boolean term encoding under its
[constructor contract](https://www.w3.org/TR/sparql11-query/#FunctionMapping).
The model does not execute conversions or establish datatype value membership.

## Date-time datatype conversion

`BindExpr::CastDateTime(operand)` records date-time datatype conversion with its
own `BindingKind::CastDateTime` capability. The evaluator owns supported source
datatypes, lexical validation, timezone treatment and result encoding under its
[constructor contract](https://www.w3.org/TR/sparql11-query/#FunctionMapping).
Casting reads no clock and inserts no implicit timezone. Nested clock operands
still remain visible to conservative analysis. Together with the numeric,
string and Boolean casts, this completes representation of the seven
constructor targets in the SPARQL 1.1 table; it does not certify their execution.

## Integer division, remainder and unary plus

`BindExpr::IntegerDiv`, `Mod` and `Pos` record separate arithmetic operations
and exact capabilities. Integer division produces an integer quotient;
remainder and unary plus retain their distinct arithmetic contracts. Ordinary
`Div`, `Neg` or `Term` support does not admit these operations. Evaluators own
supported datatypes, precision, special values, undefined results and encoding
under the [arithmetic operator contracts](https://www.w3.org/TR/xpath-functions-31/#op.numeric).
Operands retain nested scalar context; validation does not execute arithmetic.

## Per-call value generators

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

## Geographic distance expression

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

## Temporal component construction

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
