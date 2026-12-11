//! Finite temporal constructor boundary fixtures.
use datalog_structural_model::*;
pub const X: &str = r#"{"Term":{"Variable":"x"}}"#;
pub const FIXED: &str = r#"{"Term":{"Constant":"opaque component λ"}}"#;
pub const CASES: &[(&str, &str, bool)] = &[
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
pub fn fields(name: &str, present: bool) -> Vec<&str> {
    let (_, csv, optional) = CASES.iter().find(|r| r.0 == name).unwrap();
    // bounded: at most seven authored constructor operand names.
    let mut fields: Vec<_> = csv.split(',').collect();
    if *optional && present {
        fields.push("offset");
    }
    fields
}
pub fn wire(name: &str, field: &str, operand: &str, present: bool) -> String {
    // bounded: at most seven authored scalar operands.
    let parts: Vec<_> = fields(name, present)
        .iter()
        .map(|key| format!("\"{key}\":{}", if *key == field { operand } else { FIXED }))
        .collect();
    format!(
        r#"{{"ConstructTemporal":{{"{name}":{{{}}}}}}}"#,
        parts.join(",")
    )
}
pub fn expression(name: &str, field: &str, operand: &str, present: bool) -> BindExpr {
    serde_json::from_str(&wire(name, field, operand, present))
        .expect("missing temporal construction")
}
pub fn program(expr: BindExpr, recursive: bool) -> Program {
    let var = |s| Term::Variable(VariableSymbol::new(s));
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new(if recursive { "input" } else { "output" }),
            terms: vec![var("out"), var("y")],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("input"),
                terms: vec![var("x"), var("y")],
            }),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr,
            },
        ],
    )])
    .unwrap()
}
pub fn verify(p: &Program) {
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(json, *p);
    assert_eq!(binary, *p);
    assert_eq!(p.digest(), binary.digest());
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        p.validate_for(&DatalogProfile::new(p.required_capabilities(), mode))
            .unwrap();
    }
}
