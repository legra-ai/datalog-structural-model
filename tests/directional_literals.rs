//! `LANGDIR` and `STRLANGDIR` keep their operands, order and identity.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    Literal, PredicateSymbol, ProfileCheckError, Program, Rule, Term, VariableSymbol,
};

const NAMES: [&str; 3] = ["x", "y", "z"];

fn variable(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn expression(name: &str) -> Box<BindExpr> {
    Box::new(BindExpr::Term(variable(name)))
}
fn constructed(names: [&str; 3]) -> BindExpr {
    let [lexical, language, direction] = names.map(expression);
    BindExpr::StrLangDir {
        lexical,
        language,
        direction,
    }
}
fn both() -> [(BindExpr, BindingKind); 2] {
    [
        (BindExpr::LangDir(expression("z")), BindingKind::LangDir),
        (constructed(NAMES), BindingKind::StrLangDir),
    ]
}
/// A rule that gives the value to its head. It is recursive if the head is the input.
fn program(expr: BindExpr, recursive: bool) -> Program {
    let head = if recursive {
        ["out", "y", "z"].map(variable).to_vec()
    } else {
        vec![variable("out")]
    };
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new(if recursive { "input" } else { "output" }),
            terms: head,
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("input"),
                terms: NAMES.map(variable).to_vec(),
            }),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr,
            },
        ],
    )])
    .unwrap()
}

#[test]
fn both_round_trip_also_inside_other_expressions() {
    for (expr, kind) in both() {
        assert_eq!(expr.kind(), kind);
        for expr in [
            expr.clone(),
            BindExpr::Datatype(Box::new(expr.clone())),
            BindExpr::Coalesce(vec![expr, *expression("x")]),
        ] {
            let p = program(expr, false);
            let json: Program = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
            let binary: Program =
                postcard::from_bytes(&postcard::to_allocvec(&p).unwrap()).unwrap();
            assert_eq!(p, json);
            assert_eq!(p, binary);
            assert_eq!(p.digest(), json.digest());
            assert_eq!(p.digest(), binary.digest());
        }
    }
}

#[test]
fn support_for_language_tags_does_not_admit_directions() {
    for (expr, kind) in both() {
        let p = program(expr, false);
        let known = [
            BindingKind::Term,
            BindingKind::Lang,
            BindingKind::StrLang,
            BindingKind::Datatype,
        ];
        let known = known
            .into_iter()
            .fold(DatalogCapabilities::positive(), |all, kind| {
                all.with(DatalogFeature::Binding(kind))
            });
        let feature = DatalogFeature::Binding(kind);
        match p.validate_for(&DatalogProfile::new(known, EqualityMode::Default)) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(feature)
            ),
            result => panic!("expected a refusal of {kind:?}: {result:?}"),
        }
        let required = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default);
        p.validate_for(&required).unwrap();
        assert!(DatalogCapabilities::all_model_features().contains(&feature));
    }
}

#[test]
fn no_operand_can_hide_an_unbound_variable() {
    let all = NAMES.map(VariableSymbol::new).into_iter().collect();
    assert_eq!(constructed(NAMES).variables(), all);
    // The last variable is the only one of the first case.
    for (expr, _) in both() {
        for (place, name) in NAMES.iter().enumerate() {
            if !expr.variables().contains(&VariableSymbol::new(*name)) {
                continue;
            }
            let mut p = program(expr.clone(), false);
            let Literal::Positive(atom) = &mut p.rules[0].body[0] else {
                panic!("expected the input")
            };
            atom.terms.remove(place);
            assert!(p.validate().is_err());
            assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
            assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        }
    }
}

#[test]
fn a_clock_in_any_operand_remains_visible() {
    let mut cases = vec![BindExpr::LangDir(Box::new(BindExpr::Now))];
    for place in 0..NAMES.len() {
        let mut operands = NAMES.map(expression);
        *operands[place] = BindExpr::Str(Box::new(BindExpr::Now));
        let [lexical, language, direction] = operands;
        cases.push(BindExpr::StrLangDir {
            lexical,
            language,
            direction,
        });
    }
    for expr in cases {
        let p = program(expr, true);
        let required = p.required_capabilities();
        assert!(required.contains(&DatalogFeature::Binding(BindingKind::Now)));
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert!(p.check_weak_acyclicity_with_equality_mode(mode).is_err());
        }
    }
}

#[test]
fn a_recursive_construction_is_refused_as_invention() {
    for expr in [BindExpr::LangDir(expression("x")), constructed(NAMES)] {
        let p = program(expr, true);
        assert!(
            p.check_weak_acyclicity_with_equality_mode(EqualityMode::Default)
                .is_err()
        );
    }
}

#[test]
fn the_numbers_in_transport_are_appended() {
    let operand = |name: u8| [0, 0, 1, name];
    let [direction, constructed] = both().map(|(expr, _)| postcard::to_allocvec(&expr).unwrap());
    assert_eq!(direction[1..], operand(b'z'));
    assert_eq!(
        constructed[1..],
        [operand(b'x'), operand(b'y'), operand(b'z')].concat()
    );
    assert_eq!([direction[0], constructed[0]], [115, 116]);
    let kinds = [BindingKind::LangDir, BindingKind::StrLangDir];
    let last = BindingKind::ALL.len() - 2;
    assert_eq!(BindingKind::ALL[last..], kinds);
    let numbers = kinds.map(|kind| usize::from(postcard::to_allocvec(&kind).unwrap()[0]));
    assert_eq!(numbers, [last, last + 1]);
}

#[test]
fn every_operand_and_its_place_belong_to_the_digest() {
    let mut digests: Vec<_> = [
        constructed(["x", "y", "z"]),
        constructed(["y", "x", "z"]),
        constructed(["x", "z", "y"]),
        constructed(["x", "y", "y"]),
        BindExpr::StrLang(expression("x"), expression("y")),
        BindExpr::LangDir(expression("x")),
        BindExpr::LangDir(expression("y")),
        BindExpr::Lang(expression("x")),
    ]
    .into_iter()
    .map(|expr| program(expr, false).digest().to_string())
    .collect();
    let all = digests.len();
    digests.sort_unstable();
    digests.dedup();
    assert_eq!(digests.len(), all);
}

#[test]
fn the_digests_are_frozen() {
    let digests = both().map(|(expr, _)| program(expr, false).digest().to_string());
    assert_eq!(
        digests,
        [
            "ac9b0e7e2f1c778efbdb1c272d6a5195b4fb96c6900e9427b1ef167c2b0545b1",
            "9a03bad59b05deb0ab1785556598f8d238da3dc5dd0cda889a30282127af2eac"
        ]
    );
}
