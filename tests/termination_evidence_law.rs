//! A serialized termination report must identify the law that produced it.
mod support;

use datalog_structural_model::{
    ArgumentPosition, LawVersion, Program, SpecialEdge, TerminationCriterion, TerminationViolation,
    WeakAcyclicity,
};

#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Report {
    certificate: Option<WeakAcyclicity>,
    violation: Option<TerminationViolation>,
}

// These are the exact law-less report shapes accepted by law 1.
#[derive(serde::Serialize)]
struct LegacyCertificate {
    positions: usize,
    special_edges: usize,
    skolem_depth: usize,
    deepest: Option<ArgumentPosition>,
}

#[derive(serde::Serialize)]
struct LegacyViolation {
    criterion: TerminationCriterion,
    edge: SpecialEdge,
    component: Vec<ArgumentPosition>,
}

#[derive(serde::Serialize)]
struct LegacyReport {
    certificate: Option<LegacyCertificate>,
    violation: Option<LegacyViolation>,
}

fn old_report(certificate: bool) -> LegacyReport {
    let violation = support::errors::termination_violation();
    LegacyReport {
        certificate: certificate.then_some(LegacyCertificate {
            positions: 2,
            special_edges: 0,
            skolem_depth: 0,
            deepest: None,
        }),
        violation: (!certificate).then(|| LegacyViolation {
            criterion: violation.criterion(),
            edge: violation.edge().clone(),
            component: violation.component().to_vec(),
        }),
    }
}

#[test]
fn a_lawless_certificate_is_not_current_json_evidence() {
    let text = serde_json::to_string(&old_report(true)).unwrap();
    assert!(serde_json::from_str::<Report>(&text).is_err());
}

#[test]
fn a_lawless_certificate_is_not_current_postcard_evidence() {
    let bytes = postcard::to_allocvec(&old_report(true)).unwrap();
    assert!(postcard::from_bytes::<Report>(&bytes).is_err());
}

#[test]
fn a_lawless_violation_is_not_current_json_evidence() {
    let text = serde_json::to_string(&old_report(false)).unwrap();
    assert!(serde_json::from_str::<Report>(&text).is_err());
}

#[test]
fn a_lawless_violation_is_not_current_postcard_evidence() {
    let bytes = postcard::to_allocvec(&old_report(false)).unwrap();
    assert!(postcard::from_bytes::<Report>(&bytes).is_err());
}

#[test]
fn current_evidence_round_trips_inside_a_typed_report() {
    let report = Report {
        certificate: Some(Program { rules: vec![] }.check_weak_acyclicity().unwrap()),
        violation: Some(support::errors::termination_violation()),
    };
    assert_eq!(
        report.certificate.as_ref().unwrap().law_version(),
        LawVersion::new(6)
    );
    assert_eq!(
        report.violation.as_ref().unwrap().law_version(),
        LawVersion::new(6)
    );
    let text = serde_json::to_string(&report).unwrap();
    assert_eq!(serde_json::from_str::<Report>(&text).unwrap(), report);
    let bytes = postcard::to_allocvec(&report).unwrap();
    assert_eq!(postcard::from_bytes::<Report>(&bytes).unwrap(), report);
}

#[derive(serde::Serialize)]
struct VersionedCertificate {
    law_version: u32,
    positions: usize,
    special_edges: usize,
    skolem_depth: usize,
    deepest: Option<ArgumentPosition>,
}

#[derive(serde::Serialize)]
struct VersionedViolation {
    law_version: u32,
    criterion: TerminationCriterion,
    edge: SpecialEdge,
    component: Vec<ArgumentPosition>,
}

#[derive(serde::Serialize)]
struct VersionedReport {
    certificate: Option<VersionedCertificate>,
    violation: Option<VersionedViolation>,
}

#[test]
fn unsupported_laws_are_rejected_inside_json_and_postcard() {
    for version in [0, 1, 2, 3, 4, 5, 7, u32::MAX] {
        for certificate in [true, false] {
            let old = old_report(certificate);
            let report = VersionedReport {
                certificate: old.certificate.map(|value| VersionedCertificate {
                    law_version: version,
                    positions: value.positions,
                    special_edges: value.special_edges,
                    skolem_depth: value.skolem_depth,
                    deepest: value.deepest,
                }),
                violation: old.violation.map(|value| VersionedViolation {
                    law_version: version,
                    criterion: value.criterion,
                    edge: value.edge,
                    component: value.component,
                }),
            };
            let text = serde_json::to_string(&report).unwrap();
            assert!(
                serde_json::from_str::<Report>(&text).is_err(),
                "JSON law {version}"
            );
            let bytes = postcard::to_allocvec(&report).unwrap();
            assert!(
                postcard::from_bytes::<Report>(&bytes).is_err(),
                "Postcard law {version}"
            );
        }
    }
}

#[test]
fn current_law_requires_an_explicit_equality_mode() {
    for certificate in [true, false] {
        let old = old_report(certificate);
        let report = VersionedReport {
            certificate: old.certificate.map(|value| VersionedCertificate {
                law_version: 6,
                positions: value.positions,
                special_edges: value.special_edges,
                skolem_depth: value.skolem_depth,
                deepest: value.deepest,
            }),
            violation: old.violation.map(|value| VersionedViolation {
                law_version: 6,
                criterion: value.criterion,
                edge: value.edge,
                component: value.component,
            }),
        };
        assert!(serde_json::from_str::<Report>(&serde_json::to_string(&report).unwrap()).is_err());
        assert!(postcard::from_bytes::<Report>(&postcard::to_allocvec(&report).unwrap()).is_err());
    }
}

#[derive(serde::Serialize)]
struct ProducedCertificate<'a> {
    law_version: u32,
    equality_mode: datalog_structural_model::EqualityMode,
    positions: usize,
    special_edges: usize,
    skolem_depth: usize,
    deepest: Option<&'a ArgumentPosition>,
}

#[derive(serde::Serialize)]
struct ProducedViolation<'a> {
    law_version: u32,
    equality_mode: datalog_structural_model::EqualityMode,
    criterion: TerminationCriterion,
    edge: &'a SpecialEdge,
    component: &'a [ArgumentPosition],
}

#[test]
fn older_evidence_with_valid_modes_is_not_current_evidence() {
    let certificate = Program { rules: vec![] }.check_weak_acyclicity().unwrap();
    let violation = support::errors::termination_violation();
    for version in [3, 4, 5, 6] {
        let certificate = ProducedCertificate {
            law_version: version,
            equality_mode: certificate.equality_mode(),
            positions: certificate.positions(),
            special_edges: certificate.special_edges(),
            skolem_depth: certificate.skolem_depth(),
            deepest: certificate.deepest(),
        };
        let violation = ProducedViolation {
            law_version: version,
            equality_mode: violation.equality_mode(),
            criterion: violation.criterion(),
            edge: violation.edge(),
            component: violation.component(),
        };
        let certificates = vec![vec![certificate]];
        let violations = vec![vec![violation]];
        assert_eq!(
            serde_json::from_str::<Vec<Vec<WeakAcyclicity>>>(
                &serde_json::to_string(&certificates).unwrap()
            )
            .is_ok(),
            version == 6
        );
        assert_eq!(
            postcard::from_bytes::<Vec<Vec<WeakAcyclicity>>>(
                &postcard::to_allocvec(&certificates).unwrap()
            )
            .is_ok(),
            version == 6
        );
        assert_eq!(
            serde_json::from_str::<Vec<Vec<TerminationViolation>>>(
                &serde_json::to_string(&violations).unwrap()
            )
            .is_ok(),
            version == 6
        );
        assert_eq!(
            postcard::from_bytes::<Vec<Vec<TerminationViolation>>>(
                &postcard::to_allocvec(&violations).unwrap()
            )
            .is_ok(),
            version == 6
        );
    }
}
