//! Names of the kinds in an enum, so that a consumer can notice a new one.

use super::{
    AggregateComputation, AggregateGrouping, EmptyGroupPolicy, GroundTerm, Literal,
    ProgramValidationError, RuleHead, Term,
};

/// The list and the function come from one table of variants, which gives the names too. A
/// variant that is not in it does not compile.
macro_rules! kind_names {
    ($type:ident { $($kind:ident),+ $(,)? }) => {
        impl $type {
            /// The name of every kind in this model revision, in the order of the variants.
            ///
            /// A consumer that has a fallback for kinds it does not know can compare this
            /// list with its own in a test, and so notice a new kind.
            pub const KIND_NAMES: &'static [&'static str] = &[$(stringify!($kind)),+];

            /// The name of this kind, which is one of [`Self::KIND_NAMES`].
            #[must_use]
            pub const fn kind_name(&self) -> &'static str {
                match self {
                    $(Self::$kind { .. } => stringify!($kind)),+
                }
            }
        }
    };
}
kind_names!(Literal {
    Positive,
    Negative,
    Filter,
    Bind,
    Aggregate
});
kind_names!(Term {
    Variable,
    Constant,
    TripleTerm,
    Skolem
});
kind_names!(GroundTerm {
    Constant,
    TripleTerm
});
kind_names!(RuleHead {
    Atom,
    Conjunction,
    Existential,
    Disjunction,
    Falsum
});
kind_names!(AggregateGrouping { Global, Keys });
kind_names!(EmptyGroupPolicy { Omit, Emit });
kind_names!(AggregateComputation {
    Fold,
    Keyed,
    Percentile,
    CountRows,
    CountTuple,
    GroupConcat,
});
kind_names!(ProgramValidationError {
    UnsafeRule,
    UnusedExistentialVariable,
    ExistentialVariableBoundInBody,
    UnsafeNegation,
    UnsafeFilter,
    UnsafeBind,
    UnsafeAggregate,
    NestedAggregateInInnerBody,
    UnstratifiableCycle,
    NegationUnderEqualityMode,
    AggregationUnderEqualityMode,
    SkolemInBodyAtom,
    TripleTermNestingExceeded,
    InvalidSkolemArguments,
    RuleCountExceeded,
    BodyLengthExceeded,
    SkolemDepthExceeded,
});
