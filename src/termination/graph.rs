//! The position graph and [`Program::check_weak_acyclicity`].

use std::collections::{BTreeMap, BTreeSet};

use super::criterion::TerminationCriterion;
use super::edge::{ArgumentPosition, InventionKind, SpecialEdge};
use super::sources::VariableSources;
use super::verdict::WeakAcyclicity;
use super::violation::TerminationViolation;
use crate::EqualityMode;
use crate::ir::{Atom, Program, RuleHead, Term, VariableSymbol};
use crate::position::{AtomSlot, HeadAtomPath, RuleIndex, RuleSite};
use crate::scc::SuccessorGraph;
use crate::stratify::overlaps;

/// Nodes are predicate positions; an edge carries a value from a body
/// position to a head position, specially when the head invents a value.
#[derive(Debug, Default)]
struct PositionGraph {
    equality_mode: EqualityMode,
    // bounded: one node per distinct position of the finite program.
    ids: BTreeMap<ArgumentPosition, usize>,
    positions: Vec<ArgumentPosition>,
    // bounded: edges are pairs of authored occurrences, never facts.
    successors: Vec<Vec<(usize, bool)>>,
    special: Vec<SpecialEdge>,
}

impl PositionGraph {
    fn build(program: &Program, equality_mode: EqualityMode) -> Self {
        let mut graph = Self {
            equality_mode,
            ..Self::default()
        };
        // bounded: one scope per rule of the finite program.
        let scopes: Vec<_> = program
            .rules
            .iter()
            .enumerate()
            .map(|(index, rule)| VariableSources::of_body(RuleIndex::new(index), &rule.body))
            .collect();
        for (index, (rule, sources)) in program.rules.iter().zip(&scopes).enumerate() {
            let head = HeadOccurrences::new(RuleIndex::new(index), &rule.head);
            graph.add_head(&head, sources);
        }
        for (producer, rule) in program.rules.iter().enumerate() {
            let head = HeadOccurrences::new(RuleIndex::new(producer), &rule.head);
            graph.add_flows(&head, &scopes);
        }
        graph
    }

    fn node(&mut self, position: &ArgumentPosition) -> usize {
        if let Some(&id) = self.ids.get(position) {
            return id;
        }
        let id = self.positions.len();
        self.ids.insert(position.clone(), id);
        self.positions.push(position.clone());
        self.successors.push(Vec::new());
        id
    }

    fn edge(
        &mut self,
        from: &ArgumentPosition,
        to: &ArgumentPosition,
        kind: Option<InventionKind>,
    ) {
        let source = self.node(from);
        let target = self.node(to);
        self.successors[source].push((target, kind.is_some()));
        if let Some(kind) = kind {
            self.special.push(SpecialEdge {
                from: from.clone(),
                to: to.clone(),
                kind,
            });
        }
    }

    /// Edges inside one rule, from the body positions binding each head
    /// variable to the head slot holding it. An existential variable has no
    /// body source; like a Skolem term over the frontier, it gets a special
    /// edge from every body position binding a frontier variable.
    fn add_head(&mut self, head: &HeadOccurrences<'_>, sources: &VariableSources<'_>) {
        for (path, atom) in head.head.atoms() {
            for (slot, term) in atom.terms.iter().enumerate() {
                let to = head.position(path, atom, slot);
                self.node(&to);
                let wrapper = match term {
                    Term::Variable(_) | Term::Constant(_) => None,
                    Term::TripleTerm(_) => Some(InventionKind::TripleTerm),
                    Term::Skolem { .. } => Some(InventionKind::Skolem),
                };
                let mut existential = false;
                term.visit_variables(&mut |variable| {
                    existential |= head.head.is_existential(variable);
                    if let Some(kind) = sources.volatile_invention(variable) {
                        // A volatile call may generate a new value at each firing,
                        // even without data arguments. Every positive body
                        // atom controls whether this firing occurs.
                        self.add_volatile_control_edges(
                            head.rule,
                            &to,
                            sources,
                            wrapper.unwrap_or(kind),
                        );
                    }
                    for source in sources.of(variable) {
                        self.edge(&source.position, &to, wrapper.or(source.invention));
                    }
                });
                if existential {
                    if head
                        .frontier()
                        .any(|variable| sources.volatile_invention(&variable).is_some())
                    {
                        self.add_volatile_control_edges(
                            head.rule,
                            &to,
                            sources,
                            InventionKind::Existential,
                        );
                    }
                    for variable in head.frontier() {
                        for source in sources.of(&variable) {
                            self.edge(&source.position, &to, Some(InventionKind::Existential));
                        }
                    }
                }
            }
        }
    }

    /// No finite range is assumed for volatile outputs, even without data arguments.
    /// Every positive body slot controls whether this rule firing occurs.
    fn add_volatile_control_edges(
        &mut self,
        rule: RuleIndex,
        to: &ArgumentPosition,
        sources: &VariableSources<'_>,
        kind: InventionKind,
    ) {
        for body in &sources.atoms {
            for slot in 0..body.atom.arity() {
                self.edge(&body.position(rule, slot), to, Some(kind));
            }
        }
    }

    /// Ordinary edges from a head slot to the same slot of every positive
    /// body atom, in any rule, whose pattern can match the head's facts.
    fn add_flows(&mut self, head: &HeadOccurrences<'_>, scopes: &[VariableSources<'_>]) {
        let mode = self.equality_mode;
        for (path, atom) in head.head.atoms() {
            for (consumer, scope) in scopes.iter().enumerate() {
                for body in scope.atoms.iter().filter(|body| match mode {
                    EqualityMode::Default => overlaps(atom, body.atom),
                    EqualityMode::SameAs => {
                        atom.predicate == body.atom.predicate && atom.arity() == body.atom.arity()
                    }
                }) {
                    for slot in 0..atom.arity() {
                        let from = head.position(path, atom, slot);
                        let to = body.position(RuleIndex::new(consumer), slot);
                        self.edge(&from, &to, None);
                    }
                }
            }
        }
    }

    fn component_of(&self, sccs: &[BTreeSet<usize>]) -> Vec<usize> {
        // bounded: one component id per position of the finite program.
        let mut component = vec![0; self.positions.len()];
        for (index, members) in sccs.iter().enumerate() {
            for &node in members {
                component[node] = index;
            }
        }
        component
    }

    fn violation(
        &self,
        sccs: &[BTreeSet<usize>],
        component: &[usize],
    ) -> Option<TerminationViolation> {
        let edge = self
            .special
            .iter()
            .filter(|edge| component[self.ids[&edge.from]] == component[self.ids[&edge.to]])
            .min()?;
        let members = &sccs[component[self.ids[&edge.from]]];
        let positions = members
            .iter()
            .map(|&id| self.positions[id].clone())
            .collect();
        Some(TerminationViolation::new(
            TerminationCriterion::WeaklyAcyclic,
            self.equality_mode,
            edge.clone(),
            positions,
        ))
    }

    /// Longest special-edge count over the acyclic condensation. Tarjan
    /// emits sinks first, so walking components in reverse settles every
    /// predecessor before its successors.
    fn certificate(&self, sccs: &[BTreeSet<usize>], component: &[usize]) -> WeakAcyclicity {
        let mut rank = vec![0_usize; sccs.len()];
        for index in (0..sccs.len()).rev() {
            for &node in &sccs[index] {
                for &(target, special) in &self.successors[node] {
                    let target = component[target];
                    if target != index {
                        rank[target] = rank[target].max(rank[index] + usize::from(special));
                    }
                }
            }
        }
        let skolem_depth = rank.iter().copied().max().unwrap_or(0);
        let deepest = (skolem_depth > 0)
            .then(|| {
                self.ids
                    .iter()
                    .find(|&(_, &id)| rank[component[id]] == skolem_depth)
                    .map(|(position, _)| position.clone())
            })
            .flatten();
        WeakAcyclicity {
            law_version: TerminationCriterion::WeaklyAcyclic.law_version(),
            equality_mode: self.equality_mode,
            positions: self.positions.len(),
            special_edges: self.special.len(),
            skolem_depth,
            deepest,
        }
    }
}

/// The head of one rule, whose atom slots are graph nodes.
struct HeadOccurrences<'a> {
    rule: RuleIndex,
    head: &'a RuleHead,
}

impl<'a> HeadOccurrences<'a> {
    fn new(rule: RuleIndex, head: &'a RuleHead) -> Self {
        Self { rule, head }
    }

    fn position(&self, path: HeadAtomPath, atom: &Atom, slot: usize) -> ArgumentPosition {
        ArgumentPosition::new(
            atom.predicate.clone(),
            AtomSlot::new(slot),
            self.rule,
            RuleSite::Head(path),
        )
    }

    /// Head variables that are not existential: the values a witness
    /// depends on.
    fn frontier(&self) -> impl Iterator<Item = VariableSymbol> + '_ {
        self.head
            .variables()
            .into_iter()
            .filter(|variable| !self.head.is_existential(variable))
    }
}

impl SuccessorGraph for PositionGraph {
    fn node_count(&self) -> usize {
        self.positions.len()
    }

    fn successor(&self, node: usize, nth: usize) -> Option<usize> {
        self.successors[node].get(nth).map(|&(target, _)| target)
    }
}

impl Program {
    /// Check [`TerminationCriterion::WeaklyAcyclic`] on the position graph.
    ///
    /// Nodes are argument slots of atom occurrences. Inside a rule, a head
    /// variable copied directly from a body slot adds an ordinary edge; a
    /// head value built by a Skolem term, a triple term, a `BIND` or an
    /// aggregate adds a special edge from each body slot feeding it. A
    /// volatile-dependent value also receives special edges from every positive
    /// body slot controlling its firing, including later body atoms. A head
    /// slot holding an existential variable is treated like a Skolem term over
    /// the frontier: a special edge arrives from every body slot binding a
    /// non-existential head variable. Every atom of a conjunctive,
    /// existential or disjunctive head is its own occurrence. Across
    /// rules, a head slot feeds the same slot of every positive body atom
    /// whose complete pattern can match the head, so constants that keep two
    /// patterns apart break the cycle. The program is weakly acyclic when no
    /// special edge lies on a cycle, which bounds the nesting of invented
    /// values and so the number of derivable facts.
    ///
    /// The analysis reads only the program: its time and memory are bounded
    /// by program size, never by data. A program without value invention is
    /// always weakly acyclic.
    ///
    /// # Errors
    ///
    /// Returns the first cyclic special edge in canonical order, with the
    /// positions of its component.
    pub fn check_weak_acyclicity(&self) -> Result<WeakAcyclicity, TerminationViolation> {
        self.check_weak_acyclicity_with_equality_mode(EqualityMode::Default)
    }

    /// Check termination under the selected term-equality regime.
    ///
    /// Default matching retains complete-pattern unification. Under
    /// [`EqualityMode::SameAs`], any argument terms may become equal, so
    /// flows connect every occurrence of the same relation and arity.
    /// Relation symbols remain distinct from the terms equality rewrites.
    /// Evidence records the equality mode. Structural safety and equality
    /// compatibility are checked by [`Self::validate_with_equality_mode`].
    ///
    /// # Errors
    ///
    /// Returns the first cyclic special edge under this equality mode.
    pub fn check_weak_acyclicity_with_equality_mode(
        &self,
        equality_mode: EqualityMode,
    ) -> Result<WeakAcyclicity, TerminationViolation> {
        let graph = PositionGraph::build(self, equality_mode);
        let sccs = graph.strongly_connected_components();
        let component = graph.component_of(&sccs);
        match graph.violation(&sccs, &component) {
            Some(violation) => Err(violation),
            None => Ok(graph.certificate(&sccs, &component)),
        }
    }
}
