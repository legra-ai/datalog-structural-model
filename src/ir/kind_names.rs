//! Names of the kinds of literals and terms, so that a consumer can notice a new one.

use super::{GroundTerm, Literal, Term};

/// The list and the function come from one table. A variant without a name does not compile.
macro_rules! kind_names {
    ($type:ident { $($kind:pat => $name:literal),+ $(,)? }) => {
        impl $type {
            /// The name of every kind in this model revision, in the order of the variants.
            ///
            /// A consumer that has a fallback for kinds it does not know can compare this
            /// list with its own in a test, and so notice a new kind.
            pub const KIND_NAMES: &'static [&'static str] = &[$($name),+];

            /// The name of this kind, which is one of [`Self::KIND_NAMES`].
            #[must_use]
            pub const fn kind_name(&self) -> &'static str {
                match self {
                    $($kind => $name),+
                }
            }
        }
    };
}
kind_names!(Literal {
    Self::Positive(_) => "Positive",
    Self::Negative(_) => "Negative",
    Self::Filter(_) => "Filter",
    Self::Bind { .. } => "Bind",
    Self::Aggregate(_) => "Aggregate",
});
kind_names!(Term {
    Self::Variable(_) => "Variable",
    Self::Constant(_) => "Constant",
    Self::TripleTerm(_) => "TripleTerm",
    Self::Skolem { .. } => "Skolem",
});
kind_names!(GroundTerm {
    Self::Constant(_) => "Constant",
    Self::TripleTerm(_) => "TripleTerm",
});
