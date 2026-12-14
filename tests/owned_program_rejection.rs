//! Checked ownership boundaries must release rejected syntax on bounded stacks.
include!("support/owned_program_fixture.rs");
use std::{env, process::Command, thread};

#[test]
fn checked_program_and_rule_constructors_release_owned_syntax_without_recursion() {
    const CHILD: &str = "DATALOG_OWNED_PROGRAM_CHILD";
    if let Some(mode) = env::var_os(CHILD) {
        thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
                let mode = mode.to_str().unwrap();
                let mut parts = mode.split(':');
                let constructor = parts.next().unwrap();
                let shape = parts.next().unwrap();
                let depth: usize = parts.next().unwrap().parse().unwrap();
                let program = fixture(
                    shape,
                    depth,
                    ConstantSymbol::new("owned-rejection-sentinel"),
                );
                let expected = program.validate();
                assert_eq!(expected.is_ok(), shape == "accepted-scalar");
                let actual = if constructor == "program" {
                    Program::try_new(program.rules).map(|value| value.rules)
                } else {
                    assert_eq!(constructor, "rule");
                    let mut rules = program.rules;
                    let Rule { head, body } = rules.pop().unwrap();
                    Rule::try_new(head, body).map(|rule| vec![rule])
                };
                assert_eq!(actual.as_ref().map(|_| ()).map_err(Clone::clone), expected);
                if let Ok(rules) = actual {
                    release_accepted_scalar(rules);
                }
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    let mut failures = Vec::new();
    // bounded: twelve authored ownership shapes at two depths and two entrypoints.
    for constructor in ["program", "rule"] {
        for shape in [
            "aggregate",
            "head",
            "filter",
            "scalar",
            "boolean",
            "timezone-value",
            "timezone-target",
            "geographic",
            "temporal-year",
            "temporal-offset",
            "aggregate-input",
            "accepted-scalar",
        ] {
            for depth in [4, 4096] {
                let mode = format!("{constructor}:{shape}:{depth}");
                let output = Command::new(env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "checked_program_and_rule_constructors_release_owned_syntax_without_recursion",
                        "--nocapture",
                    ])
                    .env(CHILD, &mode)
                    .output()
                    .unwrap();
                if !output.status.success() {
                    failures.push(format!(
                        "{mode}: {} {}",
                        output.status,
                        String::from_utf8_lossy(&output.stderr)
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
