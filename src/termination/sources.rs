//! Where each variable of a rule gets its value: the body positions that
//! bind it, and whether a construct invents a new value on the way.

use std::collections::{BTreeMap, BTreeSet};

use super::edge::{ArgumentPosition, InventionKind};
use crate::ir::walk::Visitor;
use crate::ir::{AggregateBody, Atom, BindExpr, Literal, VariableSymbol};
use crate::position::{AtomSlot, LiteralIndex, LiteralPath, RuleIndex, RuleSite};

/// Discover invocation- or evaluator-context-driven generation through expression traversal.
#[derive(Default)]
struct VolatileUse(bool);

impl Visitor for VolatileUse {
    fn binding(&mut self, expr: &BindExpr) {
        self.0 |= matches!(
            expr,
            BindExpr::Now
                | BindExpr::Rand
                | BindExpr::Uuid
                | BindExpr::StrUuid
                | BindExpr::FreshBNode
                | BindExpr::SemanticSimilarity(..)
        );
    }
}

/// One origin of a variable's value.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Source {
    pub(super) position: ArgumentPosition,
    pub(super) invention: Option<InventionKind>,
}

impl Source {
    fn invented(&self, kind: InventionKind) -> Self {
        Self {
            position: self.position.clone(),
            invention: Some(kind),
        }
    }
}

/// A positive body atom with its location, whose slots are graph nodes.
pub(super) struct BodyAtom<'a> {
    pub(super) literal: LiteralPath,
    pub(super) atom: &'a Atom,
}

impl BodyAtom<'_> {
    pub(super) fn position(&self, rule: RuleIndex, slot: usize) -> ArgumentPosition {
        ArgumentPosition::new(
            self.atom.predicate.clone(),
            AtomSlot::new(slot),
            rule,
            RuleSite::Body(self.literal.clone()),
        )
    }
}

/// Variable origins and positive atoms of one body scope.
// bounded: variables, atoms and positions of one finite authored rule.
pub(super) struct VariableSources<'a> {
    rule: RuleIndex,
    origins: BTreeMap<&'a VariableSymbol, BTreeSet<Source>>,
    volatile: BTreeMap<&'a VariableSymbol, InventionKind>,
    pub(super) atoms: Vec<BodyAtom<'a>>,
}

impl<'a> VariableSources<'a> {
    /// Positive atoms bind the whole scope; BIND and aggregate exports follow body order.
    pub(super) fn of_body(rule: RuleIndex, body: &'a [Literal]) -> Self {
        let mut sources = Self {
            rule,
            origins: BTreeMap::new(),
            volatile: BTreeMap::new(),
            atoms: Vec::new(),
        };
        sources.add_body(body, None);
        sources
    }

    /// Origins of `variable`; empty when nothing binds it.
    pub(super) fn of(&self, variable: &VariableSymbol) -> impl Iterator<Item = &Source> {
        self.origins.get(variable).into_iter().flatten()
    }

    /// Volatile dependence survives aliases and aggregate exports. Control
    /// edges are attached after the whole body is known, including guards
    /// authored after the volatile expression.
    pub(super) fn volatile_invention(&self, variable: &VariableSymbol) -> Option<InventionKind> {
        self.volatile.get(variable).copied()
    }

    fn add_body(&mut self, body: &'a [Literal], parent: Option<&LiteralPath>) {
        // Safety makes every positive atom visible to all BIND expressions in
        // this scope, even when its literal occurs after the expression.
        for (index, literal) in body.iter().enumerate() {
            if let Literal::Positive(atom) = literal {
                self.add_atom(atom, Self::path(parent, index));
            }
        }
        // Derived bindings still see only earlier BIND/aggregate exports.
        for (index, literal) in body.iter().enumerate() {
            self.add_literal(literal, Self::path(parent, index));
        }
    }

    fn path(parent: Option<&LiteralPath>, index: usize) -> LiteralPath {
        let index = LiteralIndex::new(index);
        parent.map_or_else(|| LiteralPath::top(index), |path| path.inner(index))
    }

    fn add_literal(&mut self, literal: &'a Literal, path: LiteralPath) {
        match literal {
            // Positive atoms were seeded for this scope before derived bindings.
            Literal::Positive(_) | Literal::Negative(_) | Literal::Filter(_) => {}
            Literal::Bind { var, expr } => {
                let variables = expr.variables();
                let mut generated = VolatileUse::default();
                expr.walk(&mut generated);
                if generated.0
                    || variables
                        .iter()
                        .any(|variable| self.volatile.contains_key(variable))
                {
                    self.volatile.insert(var, InventionKind::Bind);
                }
                let invented = self.invented_from(&variables, InventionKind::Bind);
                self.origins.entry(var).or_default().extend(invented);
            }
            Literal::Aggregate(aggregate) => self.add_aggregate(aggregate, &path),
        }
    }

    fn add_atom(&mut self, atom: &'a Atom, literal: LiteralPath) {
        let body_atom = BodyAtom { literal, atom };
        for (slot, term) in atom.terms.iter().enumerate() {
            let position = body_atom.position(self.rule, slot);
            term.visit_variables(&mut |variable| {
                self.origins.entry(variable).or_default().insert(Source {
                    position: position.clone(),
                    invention: None,
                });
            });
        }
        self.atoms.push(body_atom);
    }

    /// The inner body is its own variable scope; only group keys and the
    /// folded result leave it.
    fn add_aggregate(&mut self, aggregate: &'a AggregateBody, path: &LiteralPath) {
        let mut inner = Self {
            rule: self.rule,
            origins: BTreeMap::new(),
            volatile: BTreeMap::new(),
            atoms: Vec::new(),
        };
        inner.add_body(&aggregate.inner_body, Some(path));
        for key in aggregate.group_by() {
            if let Some(kind) = inner.volatile_invention(key) {
                self.volatile.insert(key, kind);
            }
            let copied: Vec<Source> = inner.of(key).cloned().collect();
            self.origins.entry(key).or_default().extend(copied);
        }
        for binding in &aggregate.bindings {
            let variables = binding.computation.variables();
            let mut generated = VolatileUse::default();
            for operand in binding.computation.operands() {
                operand.walk(&mut generated);
            }
            if generated.0
                || variables
                    .iter()
                    .any(|var| inner.volatile_invention(var).is_some())
            {
                self.volatile
                    .insert(&binding.result_var, InventionKind::Aggregate);
            }
            let folded = inner.invented_from(&variables, InventionKind::Aggregate);
            self.origins
                .entry(&binding.result_var)
                .or_default()
                .extend(folded);
        }
        self.atoms.append(&mut inner.atoms);
    }

    fn invented_from(
        &self,
        variables: &BTreeSet<VariableSymbol>,
        kind: InventionKind,
    ) -> Vec<Source> {
        variables
            .iter()
            .flat_map(|variable| self.of(variable))
            .map(|source| source.invented(kind))
            .collect()
    }
}
