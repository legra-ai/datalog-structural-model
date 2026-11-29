//! Literal paths retain their constructor invariant through transport.

use datalog_structural_model::{LiteralIndex, LiteralPath};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Envelope<T> {
    path: T,
}

#[test]
fn nested_json_rejects_an_empty_literal_path() {
    let decoded = serde_json::from_str::<Envelope<LiteralPath>>(r#"{"path":[]}"#);
    assert!(decoded.is_err(), "empty paths have no outer literal");
}

#[test]
fn nested_postcard_rejects_an_empty_literal_path() {
    let bytes = postcard::to_allocvec(&Envelope {
        path: Vec::<LiteralIndex>::new(),
    })
    .unwrap();
    let decoded = postcard::from_bytes::<Envelope<LiteralPath>>(&bytes);
    assert!(decoded.is_err(), "empty paths have no outer literal");
}

#[test]
fn valid_literal_paths_preserve_text_and_binary_transport() {
    // bounded: one top-level and one inner path, independent of graph size.
    for path in [
        LiteralPath::top(LiteralIndex::new(2)),
        LiteralPath::top(LiteralIndex::new(2)).inner(LiteralIndex::new(5)),
    ] {
        let expected = Envelope { path };
        let json = serde_json::to_string(&expected).unwrap();
        let text = serde_json::from_str::<Envelope<LiteralPath>>(&json).unwrap();
        assert_eq!(text, expected);
        assert_eq!(text.path.outer(), LiteralIndex::new(2));
        assert!(!text.path.to_string().is_empty());
        let bytes = postcard::to_allocvec(&expected).unwrap();
        let binary = postcard::from_bytes::<Envelope<LiteralPath>>(&bytes).unwrap();
        assert_eq!(binary, expected);
        assert_eq!(binary.path.outer(), LiteralIndex::new(2));
    }
}
