//! Invalid Skolem argument tags must fail before their contents are read.

use datalog_structural_model::{Atom, ConstantSymbol, PredicateSymbol, Term, VariableSymbol};
use std::io::{self, Read};

struct PrefixOnly<'a>(&'a [u8]);

impl Read for PrefixOnly<'_> {
    fn read(&mut self, target: &mut [u8]) -> io::Result<usize> {
        if self.0.is_empty() {
            return Err(io::Error::other("invalid argument contents were requested"));
        }
        let count = target.len().min(self.0.len());
        target[..count].copy_from_slice(&self.0[..count]);
        self.0 = &self.0[count..];
        Ok(count)
    }
}

#[test]
fn json_rejects_nonflat_skolem_argument_tags_without_reading_their_contents() {
    for variant in ["Skolem", "TripleTerm"] {
        let prefix = format!(r#"{{"Skolem":{{"name":"outer","args":[{{"{variant}":"#);
        let error = serde_json::from_reader::<_, Term>(PrefixOnly(prefix.as_bytes())).unwrap_err();
        assert!(
            error.is_data(),
            "{variant}: expected structural rejection, got {error}"
        );
    }
}

#[test]
fn flat_skolem_arguments_keep_json_and_postcard_roundtrips() {
    let term = Term::try_skolem(
        ConstantSymbol::new("label"),
        vec![
            Term::Variable(VariableSymbol::new("x")),
            Term::Constant(ConstantSymbol::new("c")),
        ],
    )
    .unwrap();
    let json = serde_json::to_string(&term).unwrap();
    assert_eq!(serde_json::from_str::<Term>(&json).unwrap(), term);
    let bytes = postcard::to_allocvec(&term).unwrap();
    assert_eq!(postcard::from_bytes::<Term>(&bytes).unwrap(), term);
}

#[test]
fn postcard_rejects_nonflat_skolem_argument_tags_without_reading_their_contents() {
    for argument in [
        Term::Skolem {
            name: ConstantSymbol::new("inner"),
            args: vec![],
        },
        Term::TripleTerm(Box::new(Atom {
            predicate: PredicateSymbol::new("p"),
            terms: vec![],
        })),
    ] {
        let argument_bytes = postcard::to_allocvec(&argument).unwrap();
        let term = Term::Skolem {
            name: ConstantSymbol::new("outer"),
            args: vec![argument],
        };
        let bytes = postcard::to_allocvec(&term).unwrap();
        assert!(bytes.ends_with(&argument_bytes));
        // bounded: a single shallow fixture ending just after its invalid tag.
        let prefix = &bytes[..bytes.len() - argument_bytes.len() + 1];
        let error = postcard::from_bytes::<Term>(prefix).unwrap_err();
        assert_ne!(error, postcard::Error::DeserializeUnexpectedEnd);
    }
}
