//! Independent identities for zero, two and three results in one group.
use datalog_structural_model::{DatalogProfile, EqualityMode, Program};
#[derive(serde::Deserialize)]
struct Vector {
    name: String,
    program: Program,
    digest: String,
}
#[test]
fn independent_group_vectors_preserve_modes_order_and_empty_projection() {
    // bounded: 28 authored conformance cases, never relation rows.
    let vectors: Vec<Vector> =
        serde_json::from_str(include_str!("golden/aggregate_groups_v4.json")).unwrap();
    assert_eq!(vectors.len(), 28);
    for v in vectors {
        v.program
            .validate_for(&DatalogProfile::new(
                v.program.required_capabilities(),
                EqualityMode::Default,
            ))
            .unwrap();
        assert_eq!(v.program.digest().to_string(), v.digest, "{}", v.name);
        let json: Program =
            serde_json::from_str(&serde_json::to_string(&v.program).unwrap()).unwrap();
        let binary: Program =
            postcard::from_bytes(&postcard::to_allocvec(&v.program).unwrap()).unwrap();
        assert_eq!(json, v.program);
        assert_eq!(binary, v.program);
        assert_eq!(binary.digest(), v.program.digest());
    }
}
