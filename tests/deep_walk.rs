//! Shared structural traversal must not recurse on the native call stack.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, BuiltinFilter, DatalogFeature, FilterKind, Literal,
    PredicateSymbol, Program, Rule, Term, VariableSymbol,
};
use std::{env, process::Command, thread};

#[test]
fn deep_validation_and_requirements_use_heap_traversal() {
    const CHILD: &str = "DATALOG_DEEP_WALK_CHILD";
    if let Some(mode) = env::var_os(CHILD) {
        thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
                let mode = mode.to_str().expect("fixture mode");
                let (operation, shape) = mode.split_once(':').expect("operation and shape");
                let x = || Term::Variable(VariableSymbol::new("x"));
                let atom = |name: &str, terms| Atom {
                    predicate: PredicateSymbol::new(name),
                    terms,
                };
                let literal = if shape == "filter" {
                    let mut filter = BuiltinFilter::Bound(x());
                    for _ in 0..4096 {
                        filter = BuiltinFilter::Not(Box::new(filter));
                    }
                    Literal::Filter(filter)
                } else {
                    let mut expr = BindExpr::Term(x());
                    for _ in 0..4096 {
                        expr = if shape == "scalar" {
                            BindExpr::Pos(Box::new(expr))
                        } else {
                            BindExpr::Boolean(Box::new(BuiltinFilter::Bound(expr)))
                        };
                    }
                    Literal::Bind {
                        var: VariableSymbol::new("result"),
                        expr,
                    }
                };
                let program = Program {
                    rules: vec![Rule::new(
                        atom("out", vec![]),
                        vec![Literal::Positive(atom("input", vec![x()])), literal],
                    )],
                };
                let correct = match operation {
                    "validate" => program.validate().is_ok(),
                    "requirements" => {
                        let requirements = program.required_capabilities();
                        let expected = match shape {
                            "scalar" => DatalogFeature::Binding(BindingKind::Pos),
                            "filter" => DatalogFeature::Filter(FilterKind::Not),
                            "mixed" => DatalogFeature::Binding(BindingKind::Boolean),
                            _ => panic!("unknown fixture shape"),
                        };
                        requirements.contains(&expected)
                    }
                    _ => panic!("unknown fixture operation"),
                };
                // Isolate traversal from the separate recursive derived Drop contract.
                std::mem::forget(program);
                assert!(correct, "{mode} must retain its structural result");
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    for operation in ["validate", "requirements"] {
        for shape in ["scalar", "filter", "mixed"] {
            let mode = format!("{operation}:{shape}");
            let output = Command::new(env::current_exe().unwrap())
                .args([
                    "--exact",
                    "deep_validation_and_requirements_use_heap_traversal",
                    "--nocapture",
                ])
                .env(CHILD, &mode)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{mode} child failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}
