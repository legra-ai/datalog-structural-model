//! Ordered selection and concatenation are explicit finite program contracts.
use datalog_structural_model::*;

fn var(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn input() -> BindExpr {
    BindExpr::Term(var("value"))
}
fn computations() -> Vec<AggregateComputation> {
    let mut forms = vec![];
    for aggregator in [Aggregator::SampleAll, Aggregator::SampleDistinct] {
        forms.push(AggregateComputation::Fold {
            aggregator,
            input: input(),
        });
    }
    for aggregator in [
        KeyedAggregator::SampleArgMinAll,
        KeyedAggregator::SampleArgMinDistinct,
        KeyedAggregator::SampleArgMaxAll,
        KeyedAggregator::SampleArgMaxDistinct,
    ] {
        forms.push(AggregateComputation::Keyed {
            aggregator,
            value: input(),
            key: BindExpr::Term(var("key")),
        });
    }
    for multiplicity in [AggregateMultiplicity::All, AggregateMultiplicity::Distinct] {
        forms.push(AggregateComputation::GroupConcat {
            multiplicity,
            input: input(),
            separator: " \0λ|".to_owned(),
        });
    }
    forms
}
fn program(computation: AggregateComputation, mode: AggregateMode) -> Program {
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new("out"),
            terms: vec![var("result")],
        },
        vec![Literal::Aggregate(AggregateBody {
            bindings: vec![AggregateBinding {
                result_var: VariableSymbol::new("result"),
                computation,
                mode,
            }],
            grouping: AggregateGrouping::Global {
                empty: EmptyGroupPolicy::Emit,
            },
            inner_body: vec![Literal::Positive(Atom {
                predicate: PredicateSymbol::new("rows"),
                terms: vec![var("value"), var("key")],
            })],
        })],
    )])
    .unwrap()
}
#[test]
fn ordered_forms_preserve_checked_transport_and_exact_admission() {
    let mut digests = std::collections::BTreeSet::new();
    for computation in computations() {
        for mode in [AggregateMode::Stable, AggregateMode::Relaxed] {
            let p = program(computation.clone(), mode);
            let json: Program = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
            let binary: Program =
                postcard::from_bytes(&postcard::to_allocvec(&p).unwrap()).unwrap();
            assert_eq!(p, json);
            assert_eq!(p, binary);
            assert_eq!(p.digest(), binary.digest());
            assert!(digests.insert(p.digest()));
            let features = p.required_capabilities();
            p.validate_for(&DatalogProfile::new(
                features.clone(),
                EqualityMode::Default,
            ))
            .unwrap();
            for feature in features.iter() {
                assert!(DatalogCapabilities::all_model_features().contains(feature));
                let mut supported = DatalogCapabilities::positive();
                for other in features.iter().filter(|other| *other != feature) {
                    supported = supported.with(*other);
                }
                assert!(
                    p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default))
                        .is_err()
                );
            }
            assert!(
                p.validate_for(&DatalogProfile::new(features, EqualityMode::SameAs))
                    .is_err()
            );
        }
    }
    assert_eq!(digests.len(), 16);
}
#[test]
fn concatenation_separator_is_required_exact_text_including_empty() {
    let mut digests = std::collections::BTreeSet::new();
    for separator in ["", " ", "|", "\0", "λ", "λ\0"] {
        let p = program(
            AggregateComputation::GroupConcat {
                multiplicity: AggregateMultiplicity::All,
                input: input(),
                separator: separator.to_owned(),
            },
            AggregateMode::Stable,
        );
        assert!(digests.insert(p.digest()));
        assert!(
            p.required_capabilities()
                .contains(&DatalogFeature::GroupConcat(AggregateMultiplicity::All))
        );
        let mut wire = serde_json::to_value(&p).unwrap();
        let fields =
            wire["rules"][0]["body"][0]["Aggregate"]["bindings"][0]["computation"]["GroupConcat"]
                .as_object_mut()
                .unwrap();
        assert_eq!(fields["separator"], separator);
        fields.remove("separator");
        assert!(serde_json::from_value::<Program>(wire).is_err());
    }
}
#[test]
fn ordered_inputs_stay_inside_the_aggregate_variable_scope() {
    for computation in computations() {
        let mut p = program(computation, AggregateMode::Stable);
        let Literal::Aggregate(body) = &mut p.rules[0].body[0] else {
            unreachable!()
        };
        body.inner_body.clear();
        assert!(p.validate().is_err());
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}

#[test]
fn appended_sampling_tags_retain_exact_function_and_multiplicity() {
    for (operation, tag) in [
        (Aggregator::SampleAll, 26),
        (Aggregator::SampleDistinct, 27),
    ] {
        assert_eq!(operation.function(), AggregateFunction::Sample);
        assert_eq!(
            Aggregator::new(operation.function(), operation.multiplicity()),
            operation
        );
        assert_eq!(postcard::to_allocvec(&operation).unwrap(), [tag]);
        assert_eq!(
            postcard::from_bytes::<Aggregator>(&[tag]).unwrap(),
            operation
        );
    }
    for (operation, tag) in [
        (KeyedAggregator::SampleArgMinAll, 8),
        (KeyedAggregator::SampleArgMinDistinct, 9),
        (KeyedAggregator::SampleArgMaxAll, 10),
        (KeyedAggregator::SampleArgMaxDistinct, 11),
    ] {
        assert_eq!(
            KeyedAggregator::new(operation.function(), operation.multiplicity()),
            operation
        );
        assert_eq!(postcard::to_allocvec(&operation).unwrap(), [tag]);
        assert_eq!(
            postcard::from_bytes::<KeyedAggregator>(&[tag]).unwrap(),
            operation
        );
        assert!(operation.name().starts_with("SAMPLE_ARG"));
    }
}

#[test]
fn ordered_operands_keep_nested_generation_and_validation_evidence() {
    for mut computation in computations() {
        let operand = match &mut computation {
            AggregateComputation::Fold { input, .. }
            | AggregateComputation::GroupConcat { input, .. } => input,
            AggregateComputation::Keyed { value, .. } => value,
            _ => panic!("the ordered fixtures require a scalar input"),
        };
        *operand = BindExpr::Coalesce(vec![BindExpr::Now, input()]);
        let p = program(computation, AggregateMode::Stable);
        assert!(
            p.required_capabilities()
                .contains(&DatalogFeature::Binding(BindingKind::Now))
        );
        let decoded: Program = postcard::from_bytes(&postcard::to_allocvec(&p).unwrap()).unwrap();
        assert_eq!(p.check_weak_acyclicity(), decoded.check_weak_acyclicity());
        assert_eq!(p.required_capabilities(), decoded.required_capabilities());
    }
}
