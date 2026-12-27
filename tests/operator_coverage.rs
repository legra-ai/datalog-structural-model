//! Round-trip every modeled operator, including non-self-describing encoding.
use datalog_structural_model::*;
use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;
fn round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) {
    assert_eq!(
        &serde_json::from_str::<T>(&serde_json::to_string(value).unwrap()).unwrap(),
        value
    );
    assert_eq!(
        &postcard::from_bytes::<T>(&postcard::to_allocvec(value).unwrap()).unwrap(),
        value
    );
}
fn term() -> Term {
    Term::Constant(ConstantSymbol::new(r#"exact literal: "quoted" @EN"#))
}
fn expr() -> Box<BindExpr> {
    Box::new(BindExpr::Term(term()))
}
fn atom() -> Atom {
    Atom {
        predicate: PredicateSymbol::new("input"),
        terms: vec![Term::Variable(VariableSymbol::new("x"))],
    }
}
fn program(literal: Literal) -> Program {
    Program::try_new(vec![
        Rule::try_new(atom(), vec![Literal::Positive(atom()), literal]).unwrap(),
    ])
    .unwrap()
}
fn binding_cases() -> [BindExpr; 131] {
    [
        BindExpr::Term(term()),
        BindExpr::Add(expr(), expr()),
        BindExpr::Sub(expr(), expr()),
        BindExpr::Mul(expr(), expr()),
        BindExpr::Div(expr(), expr()),
        BindExpr::Neg(expr()),
        BindExpr::Abs(expr()),
        BindExpr::Ceil(expr()),
        BindExpr::Floor(expr()),
        BindExpr::Round(expr()),
        BindExpr::Str(expr()),
        BindExpr::StrLen(expr()),
        BindExpr::UCase(expr()),
        BindExpr::LCase(expr()),
        BindExpr::Concat(vec![BindExpr::Term(term())]),
        BindExpr::SubStr {
            value: expr(),
            start: expr(),
            len: Some(expr()),
        },
        BindExpr::StrBefore(expr(), expr()),
        BindExpr::StrAfter(expr(), expr()),
        BindExpr::Replace {
            value: expr(),
            pattern: expr(),
            replacement: expr(),
            flags: Some(expr()),
        },
        BindExpr::EncodeForUri(expr()),
        BindExpr::Md5(expr()),
        BindExpr::Sha1(expr()),
        BindExpr::Sha256(expr()),
        BindExpr::Sha384(expr()),
        BindExpr::Sha512(expr()),
        BindExpr::CastInteger(expr()),
        BindExpr::CastDecimal(expr()),
        BindExpr::CastDouble(expr()),
        BindExpr::CastFloat(expr()),
        BindExpr::CastString(expr()),
        BindExpr::Year(expr()),
        BindExpr::Month(expr()),
        BindExpr::Day(expr()),
        BindExpr::Hours(expr()),
        BindExpr::Minutes(expr()),
        BindExpr::Seconds(expr()),
        BindExpr::Timezone(expr()),
        BindExpr::Tz(expr()),
        BindExpr::Now,
        BindExpr::Lang(expr()),
        BindExpr::Iri(expr()),
        BindExpr::BNode(expr()),
        BindExpr::Coalesce(vec![BindExpr::Term(term())]),
        BindExpr::Boolean(Box::new(BuiltinFilter::Eq(*expr(), *expr()))),
        BindExpr::If {
            condition: expr(),
            then_branch: expr(),
            else_branch: expr(),
        },
        BindExpr::Datatype(expr()),
        BindExpr::StrDt(expr(), expr()),
        BindExpr::StrLang(expr(), expr()),
        BindExpr::CastBoolean(expr()),
        BindExpr::CastDateTime(expr()),
        BindExpr::IntegerDiv(expr(), expr()),
        BindExpr::Mod(expr(), expr()),
        BindExpr::Pos(expr()),
        BindExpr::Rand,
        BindExpr::Uuid,
        BindExpr::StrUuid,
        BindExpr::FreshBNode,
        BindExpr::Sqrt(expr()),
        BindExpr::Cbrt(expr()),
        BindExpr::Log(expr()),
        BindExpr::Log10(expr()),
        BindExpr::Log2(expr()),
        BindExpr::Exp(expr()),
        BindExpr::Exp10(expr()),
        BindExpr::Exp2(expr()),
        BindExpr::Sin(expr()),
        BindExpr::Cos(expr()),
        BindExpr::Asin(expr()),
        BindExpr::Acos(expr()),
        BindExpr::Tan(expr()),
        BindExpr::Atan(expr()),
        BindExpr::Sinh(expr()),
        BindExpr::Cosh(expr()),
        BindExpr::Tanh(expr()),
        BindExpr::Asinh(expr()),
        BindExpr::Acosh(expr()),
        BindExpr::Atanh(expr()),
        BindExpr::Erf(expr()),
        BindExpr::Erfc(expr()),
        BindExpr::Gamma(expr()),
        BindExpr::Lgamma(expr()),
        BindExpr::Pow(expr(), expr()),
        BindExpr::Hypot(expr(), expr()),
        BindExpr::Atan2(expr(), expr()),
        BindExpr::Pi,
        BindExpr::MinFn(vec![*expr(), *expr()]),
        BindExpr::MaxFn(vec![*expr(), *expr()]),
        BindExpr::Years(expr()),
        BindExpr::Months(expr()),
        BindExpr::Days(expr()),
        BindExpr::DurationMonths(expr()),
        BindExpr::DurationSeconds(expr()),
        BindExpr::TimeOnTimeline(expr()),
        BindExpr::DayOfWeek(expr()),
        BindExpr::ToTimezone(TimezoneAdjustment::new(*expr(), Some(*expr()))),
        BindExpr::IriWithBase(expr(), expr()),
        BindExpr::TermString(expr()),
        BindExpr::IriToUri(expr()),
        BindExpr::EscapeHtmlUri(expr()),
        BindExpr::CastAnyUri(expr()),
        BindExpr::CastDate(expr()),
        BindExpr::CastDateTimeStamp(expr()),
        BindExpr::CastDayTimeDuration(expr()),
        BindExpr::CastDuration(expr()),
        BindExpr::CastGDay(expr()),
        BindExpr::CastGMonth(expr()),
        BindExpr::CastGMonthDay(expr()),
        BindExpr::CastGYear(expr()),
        BindExpr::CastGYearMonth(expr()),
        BindExpr::CastTime(expr()),
        BindExpr::CastYearMonthDuration(expr()),
        BindExpr::GeoDistance(GeographicDistance::new(*expr(), *expr(), *expr(), *expr())),
        BindExpr::ConstructTemporal(TemporalConstructor::Duration {
            years: expr(),
            months: expr(),
            days: expr(),
            hours: expr(),
            minutes: expr(),
            seconds: expr(),
        }),
        BindExpr::ConstructTemporal(TemporalConstructor::YearMonthDuration {
            years: expr(),
            months: expr(),
        }),
        BindExpr::ConstructTemporal(TemporalConstructor::DayTimeDuration {
            days: expr(),
            hours: expr(),
            minutes: expr(),
            seconds: expr(),
        }),
        BindExpr::ConstructTemporal(TemporalConstructor::DateTime {
            year: expr(),
            month: expr(),
            day: expr(),
            hour: expr(),
            minute: expr(),
            second: expr(),
            offset: Some(expr()),
        }),
        BindExpr::ConstructTemporal(TemporalConstructor::DateTimeStamp {
            year: expr(),
            month: expr(),
            day: expr(),
            hour: expr(),
            minute: expr(),
            second: expr(),
            offset: expr(),
        }),
        BindExpr::ConstructTemporal(TemporalConstructor::Time {
            hour: expr(),
            minute: expr(),
            second: expr(),
            offset: Some(expr()),
        }),
        BindExpr::ConstructTemporal(TemporalConstructor::Date {
            year: expr(),
            month: expr(),
            day: expr(),
            offset: Some(expr()),
        }),
        BindExpr::ConstructTemporal(TemporalConstructor::GDay {
            day: expr(),
            offset: Some(expr()),
        }),
        BindExpr::ConstructTemporal(TemporalConstructor::GMonth {
            month: expr(),
            offset: Some(expr()),
        }),
        BindExpr::ConstructTemporal(TemporalConstructor::GMonthDay {
            month: expr(),
            day: expr(),
            offset: Some(expr()),
        }),
        BindExpr::ConstructTemporal(TemporalConstructor::GYearMonth {
            year: expr(),
            month: expr(),
            offset: Some(expr()),
        }),
        BindExpr::ConstructTemporal(TemporalConstructor::GYear {
            year: expr(),
            offset: Some(expr()),
        }),
        BindExpr::SemanticSimilarity(expr(), expr()),
        BindExpr::TripleTermFunction(TripleTermFunction::triple(
            BindExpr::Term(term()),
            BindExpr::Term(term()),
            BindExpr::Term(term()),
        )),
        BindExpr::TripleTermFunction(TripleTermFunction::Subject(expr())),
        BindExpr::TripleTermFunction(TripleTermFunction::Predicate(expr())),
        BindExpr::TripleTermFunction(TripleTermFunction::Object(expr())),
        BindExpr::LangDir(expr()),
        BindExpr::StrLangDir {
            lexical: expr(),
            language: expr(),
            direction: expr(),
        },
    ]
}
fn filter_cases() -> [BuiltinFilter; 27] {
    [
        BuiltinFilter::Eq(term(), term()),
        BuiltinFilter::Ne(term(), term()),
        BuiltinFilter::Lt(term(), term()),
        BuiltinFilter::Le(term(), term()),
        BuiltinFilter::Gt(term(), term()),
        BuiltinFilter::Ge(term(), term()),
        BuiltinFilter::StrStarts(term(), term()),
        BuiltinFilter::StrEnds(term(), term()),
        BuiltinFilter::Contains(term(), term()),
        BuiltinFilter::RegexMatch {
            value: term(),
            pattern: term(),
            flags: Some(term()),
        },
        BuiltinFilter::IsIri(term()),
        BuiltinFilter::IsLiteral(term()),
        BuiltinFilter::IsBlank(term()),
        BuiltinFilter::IsNumeric(term()),
        BuiltinFilter::LangMatches(term(), term()),
        BuiltinFilter::And(
            Box::new(BuiltinFilter::IsLiteral(term())),
            Box::new(BuiltinFilter::IsLiteral(term())),
        ),
        BuiltinFilter::Or(
            Box::new(BuiltinFilter::IsLiteral(term())),
            Box::new(BuiltinFilter::IsLiteral(term())),
        ),
        BuiltinFilter::Not(Box::new(BuiltinFilter::IsLiteral(term()))),
        BuiltinFilter::SameTerm(term(), term()),
        BuiltinFilter::IsInteger(term()),
        BuiltinFilter::IsDecimal(term()),
        BuiltinFilter::Bound(term()),
        BuiltinFilter::In {
            value: term(),
            candidates: vec![term(), term()],
        },
        BuiltinFilter::NotIn {
            value: term(),
            candidates: vec![term()],
        },
        BuiltinFilter::IsTriple(term()),
        BuiltinFilter::HasLang(term()),
        BuiltinFilter::HasLangDir(term()),
    ]
}

#[test]
fn every_binding_round_trips_and_requires_its_exact_capability() {
    let values = binding_cases();
    assert_eq!(values.len(), BindingKind::ALL.len());
    for (value, kind) in values.into_iter().zip(BindingKind::ALL) {
        assert_eq!(value.kind(), *kind);
        round_trip(&value);
        let p = program(Literal::Bind {
            var: VariableSymbol::new("out"),
            expr: value,
        });
        assert!(
            p.required_capabilities()
                .contains(&DatalogFeature::Binding(*kind))
        );
        round_trip(&p);
    }
}
#[test]
fn every_filter_round_trips_and_requires_its_exact_capability() {
    let values = filter_cases();
    assert_eq!(values.len(), FilterKind::ALL.len());
    for (value, kind) in values.into_iter().zip(FilterKind::ALL) {
        assert_eq!(value.kind(), *kind);
        round_trip(&value);
        let p = program(Literal::Filter(value));
        assert!(
            p.required_capabilities()
                .contains(&DatalogFeature::Filter(*kind))
        );
        round_trip(&p);
    }
}
#[test]
fn every_aggregate_round_trips_with_nested_requirements() {
    for &aggregator in Aggregator::ALL {
        let aggregate = AggregateBody {
            bindings: vec![datalog_structural_model::AggregateBinding {
                result_var: VariableSymbol::new("count"),
                computation: datalog_structural_model::AggregateComputation::Fold {
                    aggregator,
                    input: datalog_structural_model::BindExpr::Term(
                        datalog_structural_model::Term::Variable(VariableSymbol::new("x")),
                    ),
                },
                mode: datalog_structural_model::AggregateMode::Stable,
            }],
            grouping: datalog_structural_model::AggregateGrouping::Global {
                empty: datalog_structural_model::EmptyGroupPolicy::Omit,
            },
            inner_body: vec![
                Literal::Positive(atom()),
                Literal::Filter(BuiltinFilter::IsLiteral(Term::Variable(
                    VariableSymbol::new("x"),
                ))),
            ],
        };
        round_trip(&aggregate);
        let rule = Rule::try_new(
            Atom {
                predicate: PredicateSymbol::new("result"),
                terms: vec![Term::Variable(VariableSymbol::new("count"))],
            },
            vec![Literal::Aggregate(aggregate)],
        )
        .unwrap();
        let p = Program::try_new(vec![rule]).unwrap();
        let requirements = p.required_capabilities();
        assert!(requirements.contains(&DatalogFeature::Aggregate(aggregator)));
        assert!(requirements.contains(&DatalogFeature::Filter(FilterKind::IsLiteral)));
        p.validate_for(&DatalogProfile::new(requirements, EqualityMode::Default))
            .unwrap();
        round_trip(&p);
    }
}
#[test]
fn reports_and_all_capability_values_round_trip() {
    let p = program(Literal::Filter(BuiltinFilter::IsLiteral(term())));
    round_trip(&p.stratify().unwrap());
    let error = p.validate_for(&DatalogProfile::positive()).unwrap_err();
    round_trip(&error);
    round_trip(&DatalogProfile::new(
        DatalogCapabilities::all_model_features(),
        EqualityMode::SameAs,
    ));
    round_trip(&EqualityMode::Default);
    round_trip(&EqualityMode::SameAs);
}
