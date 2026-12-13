//! Variable discovery must use heap traversal for finite authored syntax.
use datalog_structural_model::{
    Atom, BindExpr, BuiltinFilter, PredicateSymbol, Term, VariableSymbol,
};
use std::{env, process::Command, thread};

#[test]
fn deep_variable_discovery_uses_heap_traversal() {
    const CHILD: &str = "DATALOG_DEEP_VARIABLES_CHILD";
    if let Some(mode) = env::var_os(CHILD) {
        thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
                let x = VariableSymbol::new("x");
                let leaf = || Term::Variable(x.clone());
                let variables = match mode.to_str().expect("fixture mode") {
                    "scalar" | "mixed" => {
                        let mut expr = BindExpr::Term(leaf());
                        for _ in 0..4096 {
                            expr = if mode == "scalar" {
                                BindExpr::Pos(Box::new(expr))
                            } else {
                                BindExpr::Boolean(Box::new(BuiltinFilter::Bound(expr)))
                            };
                        }
                        let variables = expr.variables();
                        // Isolate discovery: recursive derived Drop is a separate contract.
                        std::mem::forget(expr);
                        variables
                    }
                    "filter" => {
                        let mut filter = BuiltinFilter::Bound(leaf());
                        for _ in 0..4096 {
                            filter = BuiltinFilter::Not(Box::new(filter));
                        }
                        let variables = filter.variables();
                        std::mem::forget(filter);
                        variables
                    }
                    "term" => {
                        let mut term = leaf();
                        for _ in 0..4096 {
                            term = Term::TripleTerm(Box::new(Atom {
                                predicate: PredicateSymbol::new("triple"),
                                terms: vec![term],
                            }));
                        }
                        let variables = term.variables();
                        std::mem::forget(term);
                        variables
                    }
                    _ => panic!("unknown fixture mode"),
                };
                assert_eq!(variables, [x].into_iter().collect());
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    for mode in ["scalar", "mixed", "filter", "term"] {
        let output = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "deep_variable_discovery_uses_heap_traversal",
                "--nocapture",
            ])
            .env(CHILD, mode)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{mode} discovery child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
