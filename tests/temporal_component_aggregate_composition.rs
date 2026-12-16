//! Temporal component roles retain aggregate operand contexts and law-6 evidence.
use datalog_structural_model::*;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const FIXED: &str = r#"{"Term":{"Constant":"fixed"}}"#;
fn computations(expr: &str) -> Vec<String> {
    // bounded: seven authored aggregate operand positions in this fixture.
    vec![
        format!(r#"{{"Fold":{{"aggregator":"SumAll","input":{expr}}}}}"#),
        format!(r#"{{"Keyed":{{"aggregator":"MinArgMaxAll","value":{expr},"key":{FIXED}}}}}"#),
        format!(r#"{{"Keyed":{{"aggregator":"MaxArgMinDistinct","value":{FIXED},"key":{expr}}}}}"#),
        format!(
            r#"{{"Percentile":{{"aggregator":"ContinuousDistinct","input":{expr},"percentile":"0.50000000000000000000000000000000000001"}}}}"#
        ),
        format!(
            r#"{{"CountTuple":{{"multiplicity":"Distinct","inputs":[{expr},{FIXED},{FIXED}]}}}}"#
        ),
        format!(r#"{{"CountTuple":{{"multiplicity":"All","inputs":[{FIXED},{expr},{FIXED}]}}}}"#),
        format!(
            r#"{{"CountTuple":{{"multiplicity":"Distinct","inputs":[{FIXED},{FIXED},{expr}]}}}}"#
        ),
    ]
}
fn body(computation: &str, mode: &str, grouping: &str) -> AggregateBody {
    serde_json::from_str(&format!(r#"{{"bindings":[{{"result_var":"out","computation":{computation},"mode":"{mode}"}}],"grouping":{grouping},"inner_body":[{{"Positive":{{"predicate":"rows","terms":[{{"Variable":"x"}},{{"Variable":"y"}}]}}}}]}}"#)).expect("aggregate contract")
}
fn program(body: AggregateBody) -> Program {
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new("output"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![Literal::Aggregate(body)],
    )])
    .unwrap()
}
fn verify(p: &Program) {
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(json, *p);
    assert_eq!(binary, *p);
    assert_eq!(binary.digest(), p.digest());
    assert_eq!(binary.required_capabilities(), p.required_capabilities());
    assert_eq!(
        binary.check_weak_acyclicity().unwrap(),
        p.check_weak_acyclicity().unwrap()
    );
}
const SPECS: &[(&str, &str, bool)] = &[
    ("Duration", "years,months,days,hours,minutes,seconds", false),
    ("YearMonthDuration", "years,months", false),
    ("DayTimeDuration", "days,hours,minutes,seconds", false),
    ("DateTime", "year,month,day,hour,minute,second", true),
    (
        "DateTimeStamp",
        "year,month,day,hour,minute,second,offset",
        false,
    ),
    ("Time", "hour,minute,second", true),
    ("Date", "year,month,day", true),
    ("GDay", "day", true),
    ("GMonth", "month", true),
    ("GMonthDay", "month,day", true),
    ("GYearMonth", "year,month", true),
    ("GYear", "year", true),
];
const NAMES: &[&str] = &[
    "Duration:years",
    "Duration:months",
    "Duration:days",
    "Duration:hours",
    "Duration:minutes",
    "Duration:seconds",
    "YearMonthDuration:years",
    "YearMonthDuration:months",
    "DayTimeDuration:days",
    "DayTimeDuration:hours",
    "DayTimeDuration:minutes",
    "DayTimeDuration:seconds",
    "DateTime:year",
    "DateTime:month",
    "DateTime:day",
    "DateTime:hour",
    "DateTime:minute",
    "DateTime:second",
    "DateTime:offset",
    "DateTimeStamp:year",
    "DateTimeStamp:month",
    "DateTimeStamp:day",
    "DateTimeStamp:hour",
    "DateTimeStamp:minute",
    "DateTimeStamp:second",
    "DateTimeStamp:offset",
    "Time:hour",
    "Time:minute",
    "Time:second",
    "Time:offset",
    "Date:year",
    "Date:month",
    "Date:day",
    "Date:offset",
    "GDay:day",
    "GDay:offset",
    "GMonth:month",
    "GMonth:offset",
    "GMonthDay:month",
    "GMonthDay:day",
    "GMonthDay:offset",
    "GYearMonth:year",
    "GYearMonth:month",
    "GYearMonth:offset",
    "GYear:year",
    "GYear:offset",
];
fn component(name: &str, field: &str, operand: &str, present: bool) -> String {
    let (_, csv, optional) = SPECS.iter().find(|r| r.0 == name).unwrap();
    // bounded: at most seven authored component and offset roles.
    let mut fields: Vec<_> = csv.split(',').collect();
    if *optional && present {
        fields.push("offset");
    }
    // bounded: at most seven authored scalar operands.
    let parts: Vec<_> = fields
        .iter()
        .map(|key| format!("\"{key}\":{}", if *key == field { operand } else { FIXED }))
        .collect();
    format!(
        r#"{{"ConstructTemporal":{{"{name}":{{{}}}}}}}"#,
        parts.join(",")
    )
}
fn expression(name: &str, operand: &str) -> String {
    if name.starts_with("Cast") {
        return format!(r#"{{"{name}":{operand}}}"#);
    }
    let (target, field) = name.split_once(':').unwrap();
    component(target, field, operand, true)
}
fn field_ordinal(name: &str) -> usize {
    let (target, field) = name.split_once(':').unwrap();
    let (_, csv, _) = SPECS.iter().find(|r| r.0 == target).unwrap();
    csv.split(',')
        .chain(std::iter::once("offset"))
        .position(|key| key == field)
        .unwrap()
}
#[test]
fn components_retain_every_aggregate_position_mode_and_grouping() {
    for name in NAMES {
        for c in computations(&expression(name, X)) {
            for mode in ["Stable", "Relaxed"] {
                for grouping in [
                    r#"{"Global":{"empty":"Omit"}}"#,
                    r#"{"Global":{"empty":"Emit"}}"#,
                    r#"{"Keys":["x"]}"#,
                ] {
                    verify(&program(body(&c, mode, grouping)));
                }
            }
        }
    }
}
#[test]
fn other_capabilities_do_not_admit_aggregate_temporal_construction() {
    for name in NAMES {
        let kind: BindingKind =
            serde_json::from_str(&format!("\"Construct{}\"", name.split_once(':').unwrap().0))
                .unwrap();
        let missing = DatalogFeature::Binding(kind);
        for c in computations(&expression(name, X)) {
            let p = program(body(&c, "Relaxed", r#"{"Global":{"empty":"Emit"}}"#));
            // bounded: the finite authored feature vocabulary, excluding one temporal target.
            let supported = DatalogCapabilities::all_model_features();
            let supported = supported
                .iter()
                .filter(|feature| **feature != missing)
                .fold(DatalogCapabilities::positive(), |set, feature| {
                    set.with(*feature)
                });
            match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
                Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(missing)
                ),
                other => panic!("incorrect conversion admission {other:?}"),
            }
            assert!(matches!(
                p.validate_for(&DatalogProfile::new(
                    p.required_capabilities(),
                    EqualityMode::SameAs
                )),
                Err(ProfileCheckError::InvalidProgram(
                    ProgramValidationError::AggregationUnderEqualityMode { .. }
                ))
            ));
        }
    }
}
#[test]
fn outer_bindings_cannot_supply_component_aggregate_operands() {
    let ghost = r#"{"Term":{"Variable":"outside"}}"#;
    for name in NAMES {
        for (good, bad) in computations(&expression(name, X))
            .iter()
            .zip(computations(&expression(name, ghost)))
        {
            let mut p = program(body(good, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
            let Literal::Aggregate(b) = &mut p.rules[0].body[0] else {
                panic!("aggregate")
            };
            b.bindings[0].computation = serde_json::from_str(&bad).unwrap();
            p.rules[0].body.insert(
                0,
                Literal::Positive(Atom {
                    predicate: PredicateSymbol::new("outer"),
                    terms: vec![Term::Variable(VariableSymbol::new("outside"))],
                }),
            );
            assert!(matches!(
                p.validate(),
                Err(ProgramValidationError::UnsafeAggregate { .. })
            ));
            assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
            assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        }
    }
}
#[test]
fn limits_reach_components_in_every_aggregate_position() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}"#;
    for name in NAMES {
        for c in computations(&expression(name, quoted)) {
            let p = program(body(&c, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
            let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
                .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
            assert!(matches!(
                p.validate_for(&profile),
                Err(ProfileCheckError::InvalidProgram(
                    ProgramValidationError::TripleTermNestingExceeded { .. }
                ))
            ));
        }
    }
}
#[test]
fn component_roles_preserve_exact_nested_operand_diagnostics() {
    let bad = r#"{"Term":{"Skolem":{"name":"mint","args":[{"Constant":"not-a-variable"}]}}}"#;
    let base = format!(r#"{{"IriWithBase":[{FIXED},{bad}]}}"#);
    for name in NAMES {
        for (operand, ordinal) in [(bad, 2), (base.as_str(), 3)] {
            let good = computations(&expression(name, X)).pop().unwrap();
            let invalid = computations(&expression(name, operand)).pop().unwrap();
            let mut p = program(body(&good, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
            let Literal::Aggregate(b) = &mut p.rules[0].body[0] else {
                panic!("aggregate")
            };
            b.bindings[0].computation = serde_json::from_str(&invalid).unwrap();
            assert_eq!(
                p.validate(),
                Err(ProgramValidationError::SkolemInBodyAtom {
                    rule: RuleIndex::new(0),
                    literal: LiteralPath::top(LiteralIndex::new(0)),
                    term: TermPath::new(TermRoot::ExpressionTerm(ExpressionTermIndex::new(
                        ordinal + field_ordinal(name)
                    )))
                })
            );
            assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
            assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        }
    }
}
#[test]
fn per_call_controls_survive_direct_and_nested_component_operands() {
    for name in NAMES {
        for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
            let generated = format!("\"{generator}\"");
            let nested = format!(r#"{{"IriWithBase":[{FIXED},{generated}]}}"#);
            for operand in [generated.as_str(), nested.as_str()] {
                for c in computations(&expression(name, operand)) {
                    let p = program(body(&c, "Relaxed", r#"{"Global":{"empty":"Emit"}}"#));
                    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                        assert_eq!(
                            p.check_weak_acyclicity_with_equality_mode(mode)
                                .unwrap()
                                .special_edges(),
                            2
                        );
                    }
                    verify(&p);
                }
            }
        }
    }
}
#[test]
fn opaque_payloads_and_undefined_results_are_not_rewritten() {
    let text = serde_json::to_string(" not a valid typed value é ").unwrap();
    let payload = format!(r#"{{"Term":{{"Constant":{text}}}}}"#);
    for name in NAMES {
        let raw = expression(name, &payload);
        let expected: BindExpr = serde_json::from_str(&raw).unwrap();
        for c in computations(&raw) {
            let p = program(body(&c, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
            verify(&p);
            let Literal::Aggregate(b) = &p.rules[0].body[0] else {
                panic!("aggregate")
            };
            match &b.bindings[0].computation {
                AggregateComputation::Fold { input, .. }
                | AggregateComputation::Percentile { input, .. }
                | AggregateComputation::GroupConcat { input, .. } => assert_eq!(input, &expected),
                AggregateComputation::Keyed { value, key, .. } => {
                    assert!(value == &expected || key == &expected)
                }
                AggregateComputation::CountTuple { inputs, .. } => {
                    assert!(inputs.as_slice().contains(&expected))
                }
                AggregateComputation::CountRows { .. } => {
                    panic!("fixture requires scalar operands")
                }
            }
        }
        let failing = expression(name, r#"{"Coalesce":[]}"#);
        let fallback = format!(r#"{{"Coalesce":[{failing},{FIXED}]}}"#);
        for (a, b) in computations(&raw).iter().zip(computations(&fallback)) {
            let p = program(body(a, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
            let q = program(body(&b, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
            assert_ne!(p.digest(), q.digest());
            assert_eq!(q.rules[0].body.len(), 1);
            verify(&q);
        }
    }
}
#[test]
fn existing_casts_are_positive_controls() {
    for name in ["CastInteger", "CastString"] {
        for c in computations(&expression(name, X)) {
            verify(&program(body(
                &c,
                "Stable",
                r#"{"Global":{"empty":"Omit"}}"#,
            )));
        }
    }
}

#[test]
fn omitted_offsets_remain_explicit_unzoned_construction_in_aggregates() {
    for (name, _, optional) in SPECS {
        if !optional {
            continue;
        }
        let absent = component(name, "", FIXED, false);
        let present = component(name, "offset", r#"{"Coalesce":[]}"#, true);
        for (a, b) in computations(&absent).iter().zip(computations(&present)) {
            let p = program(body(a, "Stable", r#"{"Global":{"empty":"Emit"}}"#));
            let q = program(body(&b, "Stable", r#"{"Global":{"empty":"Emit"}}"#));
            assert_ne!(p.digest(), q.digest());
            assert!(
                !p.required_capabilities()
                    .contains(&DatalogFeature::Binding(BindingKind::Now))
            );
            verify(&p);
            verify(&q);
        }
    }
}
