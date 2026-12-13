//! Validate term shapes in the head, every body literal, and every
//! aggregate scope, reporting the exact rule, literal, and term path.
use super::walk::Visitor;
use super::{Atom, Literal, ProgramValidationError, Rule, Term, TermShapeError};
use crate::limits::ValidationLimits;
use crate::position::{
    AtomSlot, ExpressionTermIndex, LiteralIndex, LiteralPath, RuleIndex, RuleSite, TermPath,
    TermRoot,
};

/// A term-level defect found at a [`TermPath`].
enum TermFault {
    Shape(TermShapeError),
    SkolemInBody,
}

impl TermFault {
    fn into_error(self, rule: RuleIndex, site: RuleSite, term: TermPath) -> ProgramValidationError {
        match (self, site) {
            (Self::Shape(TermShapeError::TripleTermNestingExceeded { depth, limit }), site) => {
                ProgramValidationError::TripleTermNestingExceeded {
                    rule,
                    site,
                    term,
                    depth,
                    limit,
                }
            }
            (Self::Shape(TermShapeError::InvalidSkolemArguments), site) => {
                ProgramValidationError::InvalidSkolemArguments { rule, site, term }
            }
            (Self::SkolemInBody, RuleSite::Body(literal)) => {
                ProgramValidationError::SkolemInBodyAtom {
                    rule,
                    literal,
                    term,
                }
            }
            (Self::SkolemInBody, RuleSite::Head(_)) => {
                unreachable!("Skolem terms are only faults in body literals")
            }
        }
    }
}

impl Term {
    /// First fault in pre-order: a shape error at this term, a Skolem in a
    /// body, or a fault in a nested argument.
    fn locate_fault(
        &self,
        path: TermPath,
        in_body: bool,
        limits: &ValidationLimits,
    ) -> Option<(TermPath, TermFault)> {
        if let Err(error) = self.validate_node_structure_within(limits) {
            return Some((path, TermFault::Shape(error)));
        }
        enum Frame<'a> {
            Enter(&'a Term, Option<AtomSlot>),
            Leave(bool),
        }
        // bounded: traversal frames and path slots in one finite authored term.
        let mut pending = vec![Frame::Enter(self, None)];
        let mut slots = Vec::new();
        while let Some(frame) = pending.pop() {
            let (term, slot) = match frame {
                Frame::Enter(term, slot) => (term, slot),
                Frame::Leave(pop) => {
                    if pop {
                        slots.pop().expect("entered child path");
                    }
                    continue;
                }
            };
            if let Some(slot) = slot {
                slots.push(slot);
            }
            // Root depth bounds every descendant triple. Skolem argument
            // shape is independent and retains precedence over body position.
            if matches!(term, Self::Skolem { .. }) {
                if let Err(error) = term.validate_node_structure_within(limits) {
                    return Some((path.with_nested_suffix(&slots), TermFault::Shape(error)));
                }
                if in_body {
                    return Some((path.with_nested_suffix(&slots), TermFault::SkolemInBody));
                }
            }
            let args: &[Term] = match term {
                Self::Variable(_) | Self::Constant(_) => &[],
                Self::TripleTerm(atom) => &atom.terms,
                Self::Skolem { args, .. } => args,
            };
            pending.push(Frame::Leave(slot.is_some()));
            pending.extend(
                args.iter()
                    .enumerate()
                    .rev()
                    .map(|(index, term)| Frame::Enter(term, Some(AtomSlot::new(index)))),
            );
        }
        None
    }
}

impl Atom {
    fn locate_fault(
        &self,
        in_body: bool,
        limits: &ValidationLimits,
    ) -> Option<(TermPath, TermFault)> {
        self.terms.iter().enumerate().find_map(|(slot, term)| {
            let path = TermPath::new(TermRoot::Slot(AtomSlot::new(slot)));
            term.locate_fault(path, in_body, limits)
        })
    }
}

/// Visits the top-level terms of one filter or BIND expression in order.
struct ExpressionScanner<'l> {
    limits: &'l ValidationLimits,
    depth: usize,
    ordinal: usize,
    fault: Option<(TermPath, TermFault)>,
}

impl<'l> ExpressionScanner<'l> {
    fn new(limits: &'l ValidationLimits) -> Self {
        Self {
            limits,
            depth: 0,
            ordinal: 0,
            fault: None,
        }
    }
}

impl Visitor for ExpressionScanner<'_> {
    fn term(&mut self, term: &Term) {
        if self.depth == 0 && self.fault.is_none() {
            let root = TermRoot::ExpressionTerm(ExpressionTermIndex::new(self.ordinal));
            self.fault = term.locate_fault(TermPath::new(root), true, self.limits);
            self.ordinal += 1;
        }
        self.depth += 1;
    }

    fn leave_term(&mut self, _term: &Term) {
        self.depth -= 1;
    }
}

impl Literal {
    fn locate_fault(&self, limits: &ValidationLimits) -> Option<(TermPath, TermFault)> {
        match self {
            Self::Positive(atom) | Self::Negative(atom) => atom.locate_fault(true, limits),
            Self::Filter(filter) => {
                let mut scanner = ExpressionScanner::new(limits);
                filter.walk(&mut scanner);
                scanner.fault
            }
            Self::Bind { expr, .. } => {
                let mut scanner = ExpressionScanner::new(limits);
                expr.walk(&mut scanner);
                scanner.fault
            }
            Self::Aggregate(aggregate) => {
                let mut scanner = ExpressionScanner::new(limits);
                for binding in &aggregate.bindings {
                    for operand in binding.computation.operands() {
                        operand.walk(&mut scanner);
                    }
                }
                scanner.fault
            }
        }
    }
}

fn locate_in_body(
    body: &[Literal],
    limits: &ValidationLimits,
) -> Option<(LiteralPath, TermPath, TermFault)> {
    // bounded: one iterator and path step per enclosing authored aggregate.
    // Materialize the diagnostic path only for the first pre-order fault.
    let mut scopes = vec![body.iter().enumerate()];
    let mut steps = Vec::new();
    while let Some(scope) = scopes.last_mut() {
        if let Some((index, literal)) = scope.next() {
            steps.push(LiteralIndex::new(index));
            if let Some((term, fault)) = literal.locate_fault(limits) {
                return Some((LiteralPath::from_steps(steps), term, fault));
            }
            if let Literal::Aggregate(aggregate) = literal {
                scopes.push(aggregate.inner_body.iter().enumerate());
            } else {
                steps.pop().expect("entered literal");
            }
        } else {
            scopes.pop();
            if !scopes.is_empty() {
                steps.pop().expect("entered aggregate");
            }
        }
    }
    None
}

impl Rule {
    pub(super) fn validate_term_shapes(
        &self,
        rule: RuleIndex,
        limits: &ValidationLimits,
    ) -> Result<(), ProgramValidationError> {
        for (atom, value) in self.head.atoms() {
            if let Some((term, fault)) = value.locate_fault(false, limits) {
                return Err(fault.into_error(rule, RuleSite::Head(atom), term));
            }
        }
        match locate_in_body(&self.body, limits) {
            Some((literal, term, fault)) => {
                Err(fault.into_error(rule, RuleSite::Body(literal), term))
            }
            None => Ok(()),
        }
    }
}
