//! Range-restricted auxiliary rules retain conjunction and local-variable scope.
use datalog_structural_model::{
    Atom, DatalogFeature, DatalogProfile, EqualityMode, Literal, PredicateSymbol, Program, Rule,
    RuleIndex, Term, VariableSymbol,
};

fn atom(predicate: &str, variables: &[&str]) -> Atom {
    Atom {
        predicate: PredicateSymbol::new(predicate),
        terms: variables
            .iter()
            .map(|name| Term::Variable(VariableSymbol::new(*name)))
            .collect(),
    }
}

fn normalized() -> Program {
    Program {
        rules: vec![
            Rule::new(
                atom("local_witness", &["x"]),
                vec![
                    Literal::Positive(atom("edge", &["x", "y"])),
                    Literal::Positive(atom("marked", &["y"])),
                ],
            ),
            Rule::new(
                atom("answer", &["x"]),
                vec![
                    Literal::Positive(atom("eligible", &["x"])),
                    Literal::Negative(atom("local_witness", &["x"])),
                ],
            ),
        ],
    }
}

fn round_trip(program: &Program) {
    program.validate().unwrap();
    let json: Program = serde_json::from_str(&serde_json::to_string(program).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(program).unwrap()).unwrap();
    assert_eq!(program, &json);
    assert_eq!(program, &binary);
    assert_eq!(program.digest(), binary.digest());
    assert_eq!(program.stratify().unwrap(), binary.stratify().unwrap());
}

fn rejected(program: &Program, code: &str) {
    assert_eq!(program.validate().unwrap_err().code().as_str(), code);
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(program).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(program).unwrap()).is_err());
}

#[test]
fn correlated_conjunction_closes_its_witness_relation_before_negation() {
    let program = normalized();
    round_trip(&program);
    let schedule = program.stratify().unwrap();
    assert_eq!(schedule.stratum_of_rule(RuleIndex::new(0)), Some(0));
    assert_eq!(schedule.stratum_of_rule(RuleIndex::new(1)), Some(1));
    assert_eq!(program.rules[0].head.atoms().count(), 1);
    assert_eq!(program.rules[0].body.len(), 2);
    assert_eq!(program.rules[1].body.len(), 2);
}

#[test]
fn local_variables_cannot_escape_the_auxiliary_rule() {
    let mut program = normalized();
    program.rules[1].head = atom("answer", &["x", "y"]).into();
    rejected(&program, "unsafe-rule");
}

#[test]
fn negating_an_atom_does_not_existentially_bind_its_variables() {
    let program = Program {
        rules: vec![Rule::new(
            atom("answer", &["x"]),
            vec![
                Literal::Positive(atom("eligible", &["x"])),
                Literal::Negative(atom("edge", &["x", "y"])),
            ],
        )],
    };
    rejected(&program, "unsafe-negation");
}

#[test]
fn uncorrelated_conjunction_has_a_nullary_witness_relation() {
    let program = Program {
        rules: vec![
            Rule::new(
                atom("local_witness", &[]),
                vec![
                    Literal::Positive(atom("edge", &["y", "z"])),
                    Literal::Positive(atom("marked", &["z"])),
                ],
            ),
            Rule::new(
                atom("answer", &["x"]),
                vec![
                    Literal::Positive(atom("eligible", &["x"])),
                    Literal::Negative(atom("local_witness", &[])),
                ],
            ),
        ],
    };
    round_trip(&program);
    assert_eq!(program.stratify().unwrap().rule_stratum, vec![0, 1]);
}

#[test]
fn normalization_does_not_hide_recursive_negation() {
    let mut program = normalized();
    program.rules[0]
        .body
        .push(Literal::Positive(atom("answer", &["x"])));
    rejected(&program, "unstratifiable-cycle");
    // Positive recursion is the control: only the negative edge is forbidden.
    program.rules[1].body[1] = Literal::Positive(atom("local_witness", &["x"]));
    round_trip(&program);
    assert_eq!(program.stratify().unwrap().rule_stratum, vec![0, 0]);
}

#[test]
fn normalization_retains_exact_negation_admission_and_equality_restrictions() {
    let program = normalized();
    assert!(
        program
            .required_capabilities()
            .contains(&DatalogFeature::StratifiedNegation)
    );
    assert!(program.validate_for(&DatalogProfile::positive()).is_err());
    program.validate_for(&DatalogProfile::stratified()).unwrap();
    assert!(
        program
            .validate_with_equality_mode(EqualityMode::SameAs)
            .is_err()
    );
}
