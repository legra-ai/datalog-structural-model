//! Canonical preimages of programs, rules, literals, atoms and terms.

use super::{
    domain::{CanonicalPreimage, DomainDigest},
    output::ProgramDigest,
    sink::PreimageSink,
};
use crate::{
    AggregateBody, AggregateComputation, Aggregator, Atom, ConstantSymbol, HeadConjunction,
    KeyedAggregator, Literal, PredicateSymbol, Program, Rule, RuleHead, Term, VariableSymbol,
};

/// Leading count of every non-atomic head. An atomic head starts with its
/// predicate's text length, which can never be `u64::MAX`, so this prefix
/// keeps atomic-head preimages byte-identical to the original encoding while
/// staying unambiguous.
const NON_ATOMIC_HEAD: u64 = u64::MAX;

impl DomainDigest for Program {
    const DOMAIN: &'static str = "datalog-structural-model/program-digest/v4";
    type Output = ProgramDigest;
}

impl CanonicalPreimage for Program {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        Rule::write_sequence(&self.rules, sink);
    }
}

impl CanonicalPreimage for Rule {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        self.head.write_preimage(sink);
        Literal::write_sequence(&self.body, sink);
    }
}

impl CanonicalPreimage for RuleHead {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        if let Self::Atom(atom) = self {
            atom.write_preimage(sink);
            return;
        }
        sink.word64(NON_ATOMIC_HEAD);
        match self {
            Self::Atom(_) => unreachable!("atomic heads were written above"),
            Self::Conjunction(conjunction) => {
                sink.tag(0);
                conjunction.write_preimage(sink);
            }
            Self::Existential {
                variables,
                conjunction,
            } => {
                sink.tag(1);
                VariableSymbol::write_sequence(variables.variables(), sink);
                conjunction.write_preimage(sink);
            }
            Self::Disjunction(disjunction) => {
                sink.tag(2);
                HeadConjunction::write_sequence(disjunction.disjuncts(), sink);
            }
            Self::Falsum => sink.tag(3),
        }
    }
}

impl CanonicalPreimage for HeadConjunction {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        Atom::write_sequence(self.atoms(), sink);
    }
}

impl CanonicalPreimage for Atom {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        self.predicate.write_preimage(sink);
        Term::write_sequence(&self.terms, sink);
    }
}

impl CanonicalPreimage for PredicateSymbol {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        sink.text(self.as_str());
    }
}

impl CanonicalPreimage for VariableSymbol {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        sink.text(self.as_str());
    }
}

impl CanonicalPreimage for ConstantSymbol {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        sink.text(self.as_str());
    }
}

impl CanonicalPreimage for Term {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        match self {
            Self::Variable(var) => {
                sink.tag(0);
                var.write_preimage(sink);
            }
            Self::Constant(constant) => {
                sink.tag(1);
                constant.write_preimage(sink);
            }
            Self::TripleTerm(atom) => {
                sink.tag(2);
                atom.write_preimage(sink);
            }
            Self::Skolem { name, args } => {
                sink.tag(3);
                name.write_preimage(sink);
                Self::write_sequence(args, sink);
            }
        }
    }
}

impl CanonicalPreimage for Literal {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        match self {
            Self::Positive(atom) => {
                sink.tag(0);
                atom.write_preimage(sink);
            }
            Self::Negative(atom) => {
                sink.tag(1);
                atom.write_preimage(sink);
            }
            Self::Filter(filter) => {
                sink.tag(2);
                filter.write_preimage(sink);
            }
            Self::Bind { var, expr } => {
                sink.tag(3);
                var.write_preimage(sink);
                expr.write_preimage(sink);
            }
            Self::Aggregate(body) => {
                sink.tag(4);
                body.write_preimage(sink);
            }
        }
    }
}

impl CanonicalPreimage for Aggregator {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        sink.tag(match self {
            Self::CountDistinct => 0,
            Self::SumAll => 1,
            Self::MinAll => 2,
            Self::MaxAll => 3,
            Self::AvgAll => 4,
            Self::CountAll => 5,
            Self::SumDistinct => 6,
            Self::MinDistinct => 7,
            Self::MaxDistinct => 8,
            Self::AvgDistinct => 9,
            Self::ProductAll => 10,
            Self::ProductDistinct => 11,
            Self::CountMinAll => 12,
            Self::CountMinDistinct => 13,
            Self::CountMaxAll => 14,
            Self::CountMaxDistinct => 15,
            Self::StdDevPopAll => 16,
            Self::StdDevPopDistinct => 17,
            Self::StdDevSampAll => 18,
            Self::StdDevSampDistinct => 19,
            Self::VarPopAll => 20,
            Self::VarPopDistinct => 21,
            Self::VarSampAll => 22,
            Self::VarSampDistinct => 23,
            Self::ModeAll => 24,
            Self::ModeDistinct => 25,
            Self::SampleAll => 26,
            Self::SampleDistinct => 27,
        });
    }
}

impl CanonicalPreimage for AggregateBody {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        crate::AggregateBinding::write_sequence(&self.bindings, sink);
        self.grouping.write_preimage(sink);
        Literal::write_sequence(&self.inner_body, sink);
    }
}

impl Program {
    /// Canonical content identity of this program as authored.
    ///
    /// Rule order, body literal order and argument order are significant.
    /// The digest is computed from a versioned, length-framed preimage and
    /// never from a Serde encoding.
    #[must_use]
    pub fn digest(&self) -> ProgramDigest {
        DomainDigest::digest(self)
    }
}

impl CanonicalPreimage for AggregateComputation {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        match self {
            Self::Fold { aggregator, input } => {
                sink.tag(0);
                aggregator.write_preimage(sink);
                input.write_preimage(sink);
            }
            Self::Keyed {
                aggregator,
                value,
                key,
            } => {
                sink.tag(1);
                aggregator.write_preimage(sink);
                value.write_preimage(sink);
                key.write_preimage(sink);
            }
            Self::Percentile {
                aggregator,
                input,
                percentile,
            } => {
                sink.tag(2);
                aggregator.write_preimage(sink);
                input.write_preimage(sink);
                sink.text(percentile.as_str());
            }
            Self::CountRows { multiplicity } => {
                sink.tag(3);
                multiplicity.write_preimage(sink);
            }
            Self::CountTuple {
                multiplicity,
                inputs,
            } => {
                sink.tag(4);
                multiplicity.write_preimage(sink);
                crate::BindExpr::write_sequence(inputs.as_slice(), sink);
            }
            Self::GroupConcat {
                multiplicity,
                input,
                separator,
            } => {
                sink.tag(5);
                multiplicity.write_preimage(sink);
                input.write_preimage(sink);
                sink.text(separator);
            }
        }
    }
}
impl CanonicalPreimage for KeyedAggregator {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        sink.tag(match self {
            Self::MinArgMinAll => 0,
            Self::MinArgMinDistinct => 1,
            Self::MaxArgMinAll => 2,
            Self::MaxArgMinDistinct => 3,
            Self::MinArgMaxAll => 4,
            Self::MinArgMaxDistinct => 5,
            Self::MaxArgMaxAll => 6,
            Self::MaxArgMaxDistinct => 7,
            Self::SampleArgMinAll => 8,
            Self::SampleArgMinDistinct => 9,
            Self::SampleArgMaxAll => 10,
            Self::SampleArgMaxDistinct => 11,
        });
    }
}

impl CanonicalPreimage for crate::AggregateMode {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        sink.tag(match self {
            Self::Stable => 0,
            Self::Relaxed => 1,
        });
    }
}
impl CanonicalPreimage for crate::AggregateMultiplicity {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        sink.tag(match self {
            Self::All => 0,
            Self::Distinct => 1,
        });
    }
}
impl CanonicalPreimage for crate::PercentileAggregator {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        sink.tag(match self {
            Self::ContinuousAll => 0,
            Self::ContinuousDistinct => 1,
            Self::DiscreteAll => 2,
            Self::DiscreteDistinct => 3,
        });
    }
}
impl CanonicalPreimage for crate::AggregateGrouping {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        match self {
            Self::Global { empty } => {
                sink.tag(0);
                sink.tag(match empty {
                    crate::EmptyGroupPolicy::Omit => 0,
                    crate::EmptyGroupPolicy::Emit => 1,
                });
            }
            Self::Keys(keys) => {
                sink.tag(1);
                VariableSymbol::write_sequence(keys.as_slice(), sink);
            }
        }
    }
}

impl CanonicalPreimage for crate::AggregateBinding {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        self.result_var.write_preimage(sink);
        self.computation.write_preimage(sink);
        self.mode.write_preimage(sink);
    }
}
