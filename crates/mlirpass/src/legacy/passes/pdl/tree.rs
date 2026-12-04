//! PredicateTree.cpp: the predicates each `pdl.pattern` checks, ordered and merged across the
//! patterns into one tree of matcher nodes

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::{pdl, Attribute, Type};

use super::predicate::{Pos, PosId, Predicate, Preds, Qual, QualId};
use super::root_ordering::{Graph, OptimalBranching};
use crate::{Body, OpId, ValueId};

/// A predicate at a position
#[derive(Clone, Copy)]
pub struct Positional {
    pub pos: PosId,
    pub question: QualId,
    pub answer: QualId,
}

pub enum NodeKind {
    Bool { answer: QualId, success: Option<Box<Node>> },
    Switch { children: Vec<(QualId, Option<Box<Node>>)> },
    Success { pattern: OpId, root: ValueId },
    Exit,
}

/// `MatcherNode`
pub struct Node {
    pub kind: NodeKind,
    pub pos: Option<PosId>,
    pub question: Option<QualId>,
    pub failure: Option<Box<Node>>,
}

/// The `pdl.rewrite` that ends the pattern `pattern`
pub fn rewriter_of(b: &Body<'_>, pattern: OpId) -> Option<OpId> {
    let p = b[pattern].typed::<pdl::PatternOp>()?;
    let blk = *b[p.body_region].blocks.first()?;
    b.block_ops(blk).into_iter().rev().find(|o| b[*o].is::<pdl::RewriteOp>())
}

pub fn is_range(t: &Type<'_>) -> bool {
    matches!(t, Type::Extended(e) if e.name == "pdl.range")
}

/// The parent and operand index a value is reached from, walking down from a root
#[derive(Clone, Copy)]
struct OpIndex {
    parent: Option<ValueId>,
    index: Option<u32>,
}

/// What builds the predicate lists: the patterns' IR, the uniqued predicates and the position of
/// each value of the patterns
pub struct Builder<'b, 'a> {
    pub body: &'b Body<'a>,
    pub preds: Preds<'a>,
    pub inputs: BTreeMap<ValueId, PosId>,
}

fn int_of(a: &Attribute<'_>) -> Option<u32> {
    a.int().ok().map(|v| v as u32)
}

impl<'a> Builder<'_, 'a> {
    fn ty(&self, v: ValueId) -> &Type<'a> {
        &self.body[v].ty
    }

    fn def<T: mlirformat::Op<'a>>(&self, v: ValueId) -> Option<&T> {
        self.body[self.body.def_op(v)?].typed::<T>()
    }

    fn push(list: &mut Vec<Positional>, pos: PosId, (question, answer): Predicate) {
        list.push(Positional { pos, question, answer });
    }

    fn non_range(&self, vs: &[ValueId]) -> u32 {
        vs.iter().filter(|v| !is_range(self.ty(**v))).count() as u32
    }

    /// The generic `getTreePredicates`: records the position of `val`, or an equality with the
    /// position it already has
    fn tree(&mut self, list: &mut Vec<Positional>, val: ValueId, pos: PosId) {
        if let Some(&existing) = self.inputs.get(&val) {
            let d = self.body.def_op(val);
            let structural = d.is_some_and(|o| {
                let n = &self.body[o];
                n.is::<pdl::AttributeOp>() || n.is::<pdl::OperandOp>() || n.is::<pdl::OperandsOp>() || n.is::<pdl::OperationOp>() || n.is::<pdl::TypeOp>()
            });
            if structural {
                // std::minmax(pos, existing) by depth
                let (min, max) = if self.preds.depth(existing) < self.preds.depth(pos) { (existing, pos) } else { (pos, existing) };
                let p = self.preds.equal_to(min);
                Self::push(list, max, p);
            }
            return;
        }
        self.inputs.insert(val, pos);
        match self.preds.pos[pos] {
            Pos::Attribute { .. } => self.attribute_tree(list, val, pos),
            Pos::Operation { .. } => self.operation_tree(list, val, pos, None),
            Pos::Type { .. } => self.type_tree(list, val, pos),
            Pos::Operand { .. } | Pos::OperandGroup { .. } => self.operand_tree(list, val, pos),
            _ => unreachable!("unexpected position kind"),
        }
    }

    fn attribute_tree(&mut self, list: &mut Vec<Positional>, val: ValueId, pos: PosId) {
        let p = self.preds.is_not_null();
        Self::push(list, pos, p);
        if let Some(attr) = self.def::<pdl::AttributeOp>(val).cloned() {
            if let Some(&t) = attr.value_type.first() {
                let tp = self.preds.type_of(pos);
                self.tree(list, t, tp);
            } else if let Some(v) = attr.value {
                let p = self.preds.attribute_constraint(v);
                Self::push(list, pos, p);
            }
        }
    }

    fn operand_tree(&mut self, list: &mut Vec<Positional>, val: ValueId, pos: PosId) {
        let variadic = is_range(self.ty(val));
        let Some(d) = self.body.def_op(val) else { return };
        let value_type = if let Some(o) = self.body[d].typed::<pdl::OperandOp>() {
            Some((true, o.value_type.first().copied()))
        } else {
            self.body[d].typed::<pdl::OperandsOp>().map(|o| (false, o.value_type.first().copied()))
        };
        if let Some((single, t)) = value_type {
            if single || matches!(self.preds.pos[pos], Pos::OperandGroup { group: Some(_), .. }) {
                let p = self.preds.is_not_null();
                Self::push(list, pos, p);
            }
            if let Some(t) = t {
                let tp = self.preds.type_of(pos);
                self.tree(list, t, tp);
            }
            return;
        }
        let result = if let Some(r) = self.body[d].typed::<pdl::ResultOp>() {
            Some((true, r.parent, int_of(&r.index)))
        } else {
            self.body[d].typed::<pdl::ResultsOp>().map(|r| (false, r.parent, r.index.as_ref().and_then(int_of)))
        };
        let Some((single, parent, index)) = result else { return };
        if index.is_some() {
            let p = self.preds.is_not_null();
            Self::push(list, pos, p);
        }
        let parent_pos = self.preds.op_of(pos);
        let p = self.preds.is_not_null();
        Self::push(list, parent_pos, p);
        let result_pos = if single { self.preds.result(parent_pos, index.unwrap_or(0)) } else { self.preds.result_group(parent_pos, index, variadic) };
        let p = self.preds.equal_to(pos);
        Self::push(list, result_pos, p);
        self.tree(list, parent, parent_pos);
    }

    fn operation_tree(&mut self, list: &mut Vec<Positional>, val: ValueId, pos: PosId, ignore: Option<u32>) {
        let Some(op) = self.def::<pdl::OperationOp>(val).cloned() else { return };
        if !self.preds.is_root(pos) {
            let p = self.preds.is_not_null();
            Self::push(list, pos, p);
        }
        if let Some(Attribute::Str { lit, .. }) = &op.op_name {
            let p = self.preds.operation_name(lit);
            Self::push(list, pos, p);
        }
        let operands = &op.operand_values;
        let min_operands = self.non_range(operands);
        if min_operands as usize != operands.len() {
            if min_operands != 0 {
                let p = self.preds.operand_count_at_least(min_operands);
                Self::push(list, pos, p);
            }
        } else {
            let p = self.preds.operand_count(min_operands);
            Self::push(list, pos, p);
        }
        let types = &op.type_values;
        let min_results = self.non_range(types);
        if min_results as usize == types.len() {
            let p = self.preds.result_count(types.len() as u32);
            Self::push(list, pos, p);
        } else if min_results != 0 {
            let p = self.preds.result_count_at_least(min_results);
            Self::push(list, pos, p);
        }
        let names: Vec<String> = match &op.attribute_value_names {
            Attribute::Array(xs) => xs.iter().map(|x| if let Attribute::Str { lit, .. } = x { String::from(&**lit) } else { String::new() }).collect(),
            _ => Vec::new(),
        };
        for (name, attr) in names.iter().zip(op.attribute_values.iter()) {
            let ap = self.preds.attribute(pos, name);
            self.tree(list, *attr, ap);
        }
        if operands.len() == 1 && is_range(self.ty(operands[0])) {
            if self.preds.is_root(pos) || self.preds.is_operand_defining_op(pos) {
                let all = self.preds.all_operands(pos);
                self.tree(list, operands[0], all);
            }
        } else {
            let mut variable = false;
            for (i, v) in operands.iter().enumerate() {
                let variadic = is_range(self.ty(*v));
                variable |= variadic;
                if ignore == Some(i as u32) {
                    continue;
                }
                let p = if variable { self.preds.operand_group(pos, Some(i as u32), variadic) } else { self.preds.operand(pos, i as u32) };
                self.tree(list, *v, p);
            }
        }
        if types.len() == 1 && is_range(self.ty(types[0])) {
            let all = self.preds.all_results(pos);
            let tp = self.preds.type_of(all);
            self.tree(list, types[0], tp);
            return;
        }
        let mut variable = false;
        for (i, t) in types.iter().enumerate() {
            let variadic = is_range(self.ty(*t));
            variable |= variadic;
            let rp = if variable { self.preds.result_group(pos, Some(i as u32), variadic) } else { self.preds.result(pos, i as u32) };
            let p = self.preds.is_not_null();
            Self::push(list, rp, p);
            let tp = self.preds.type_of(rp);
            self.tree(list, *t, tp);
        }
    }

    fn type_tree(&mut self, list: &mut Vec<Positional>, val: ValueId, pos: PosId) {
        let a = if let Some(t) = self.def::<pdl::TypeOp>(val) {
            t.constant_type.clone()
        } else {
            self.def::<pdl::TypesOp>(val).and_then(|t| t.constant_types.clone())
        };
        if let Some(a) = a {
            let p = self.preds.type_constraint(a);
            Self::push(list, pos, p);
        }
    }

    /// `getNonTreePredicates`
    fn non_tree(&mut self, list: &mut Vec<Positional>, pattern_ops: &[OpId]) {
        for &o in pattern_ops {
            let n = &self.body[o];
            if let Some(a) = n.typed::<pdl::AttributeOp>() {
                let v = n.results[0];
                if !self.inputs.contains_key(&v) {
                    let value = a.value.clone().expect("expected non-tree `pdl.attribute` to contain a value");
                    let p = self.preds.attribute_literal(value);
                    self.inputs.insert(v, p);
                }
            } else if let Some(c) = n.typed::<pdl::ApplyNativeConstraintOp>() {
                let c = c.clone();
                let results = n.results.to_vec();
                let all: Vec<PosId> = c.args.iter().map(|a| self.inputs[a]).collect();
                // the first deepest
                let mut pos = all[0];
                for &p in &all[1..] {
                    if self.preds.depth(p) > self.preds.depth(pos) {
                        pos = p;
                    }
                }
                let name = if let Attribute::Str { lit, .. } = &c.name { String::from(&**lit) } else { String::new() };
                let negated = matches!(c.is_negated, Some(Attribute::Bool(true)) | Some(Attribute::Unit));
                let types: Vec<Type<'a>> = results.iter().map(|r| self.body[*r].ty.clone()).collect();
                let pred = self.preds.constraint(name, all, types, negated);
                for (i, r) in results.iter().enumerate() {
                    let cp = self.preds.constraint_position(pred.0, i as u32);
                    match self.inputs.get(r) {
                        Some(&existing) => {
                            let (mut first, mut second) = (cp, existing);
                            if self.preds.depth(second) < self.preds.depth(first) {
                                core::mem::swap(&mut first, &mut second);
                            }
                            let p = self.preds.equal_to(first);
                            Self::push(list, second, p);
                        }
                        None => {
                            self.inputs.insert(*r, cp);
                        }
                    }
                }
                Self::push(list, pos, pred);
            } else if let Some(r) = n.typed::<pdl::ResultOp>() {
                let v = n.results[0];
                if self.inputs.contains_key(&v) {
                    continue;
                }
                let (parent, index) = (r.parent, int_of(&r.index).unwrap_or(0));
                let parent_pos = self.inputs[&parent];
                let rp = self.preds.result(parent_pos, index);
                self.inputs.insert(v, rp);
                let p = self.preds.is_not_null();
                Self::push(list, rp, p);
            } else if let Some(r) = n.typed::<pdl::ResultsOp>() {
                let v = n.results[0];
                if self.inputs.contains_key(&v) {
                    continue;
                }
                let (parent, index) = (r.parent, r.index.as_ref().and_then(int_of));
                let parent_pos = self.inputs[&parent];
                let variadic = is_range(&self.body[v].ty);
                let rp = self.preds.result_group(parent_pos, index, variadic);
                self.inputs.insert(v, rp);
                if index.is_some() {
                    let p = self.preds.is_not_null();
                    Self::push(list, rp, p);
                }
            } else if let Some(t) = n.typed::<pdl::TypeOp>() {
                let v = n.results[0];
                if !self.inputs.contains_key(&v) {
                    let a = t.constant_type.clone().expect("expected non-tree `pdl.type` to contain a value");
                    let p = self.preds.type_literal(a);
                    self.inputs.insert(v, p);
                }
            } else if let Some(t) = n.typed::<pdl::TypesOp>() {
                let v = n.results[0];
                if !self.inputs.contains_key(&v) {
                    let a = t.constant_types.clone().expect("expected non-tree `pdl.types` to contain a value");
                    let p = self.preds.type_literal(a);
                    self.inputs.insert(v, p);
                }
            }
        }
    }

    fn pattern_ops(&self, pattern: OpId) -> Vec<OpId> {
        let Some(p) = self.body[pattern].typed::<pdl::PatternOp>() else { return Vec::new() };
        self.body[p.body_region].blocks.first().map(|b| self.body.block_ops(*b)).unwrap_or_default()
    }

    fn rewriter_root(&self, pattern: OpId) -> Option<ValueId> {
        let r = rewriter_of(self.body, pattern)?;
        self.body[r].typed::<pdl::RewriteOp>()?.root.first().copied()
    }

    fn operation_values(&self, ops: &[OpId]) -> Vec<ValueId> {
        ops.iter().filter(|o| self.body[**o].is::<pdl::OperationOp>()).map(|o| self.body[*o].results[0]).collect()
    }

    /// `detectRoots`
    fn detect_roots(&self, pattern: OpId) -> Vec<ValueId> {
        let ops = self.pattern_ops(pattern);
        let mut used: BTreeSet<ValueId> = BTreeSet::new();
        for o in &ops {
            let Some(op) = self.body[*o].typed::<pdl::OperationOp>() else { continue };
            for v in &op.operand_values {
                if let Some(r) = self.def::<pdl::ResultOp>(*v) {
                    used.insert(r.parent);
                } else if let Some(r) = self.def::<pdl::ResultsOp>(*v) {
                    used.insert(r.parent);
                }
            }
        }
        if let Some(root) = self.rewriter_root(pattern) {
            used.remove(&root);
        }
        self.operation_values(&ops).into_iter().filter(|v| !used.contains(v)).collect()
    }

    /// `buildCostGraph`
    fn cost_graph(&self, roots: &[ValueId], graph: &mut Graph, parent_maps: &mut BTreeMap<ValueId, BTreeMap<ValueId, OpIndex>>) {
        let mut connectors: Vec<(ValueId, Vec<(ValueId, u32)>)> = Vec::new();
        for &root in roots {
            let mut to_visit: VecDeque<(ValueId, Option<ValueId>, Option<u32>, u32)> = VecDeque::new();
            to_visit.push_back((root, None, None, 0));
            let parent_map = parent_maps.entry(root).or_default();
            while let Some((value, parent, index, depth)) = to_visit.pop_front() {
                if parent_map.contains_key(&value) {
                    continue;
                }
                parent_map.insert(value, OpIndex { parent, index });
                match connectors.iter_mut().find(|(v, _)| *v == value) {
                    Some((_, l)) => l.push((root, depth)),
                    None => connectors.push((value, alloc::vec![(root, depth)])),
                }
                if let Some(op) = self.def::<pdl::OperationOp>(value) {
                    let operands = &op.operand_values;
                    if operands.len() == 1 && is_range(self.ty(operands[0])) {
                        to_visit.push_back((operands[0], Some(value), None, depth + 1));
                        continue;
                    }
                    for (i, v) in operands.iter().enumerate() {
                        to_visit.push_back((*v, Some(value), Some(i as u32), depth + 1));
                    }
                } else if let Some(r) = self.def::<pdl::ResultOp>(value) {
                    to_visit.push_back((r.parent, Some(value), int_of(&r.index), depth));
                } else if let Some(r) = self.def::<pdl::ResultsOp>(value) {
                    to_visit.push_back((r.parent, Some(value), r.index.as_ref().and_then(int_of), depth));
                }
            }
        }
        let mut next_id = 0;
        for (value, roots_depths) in &connectors {
            if roots_depths.len() == 1 {
                continue;
            }
            for (pi, p) in roots_depths.iter().enumerate() {
                for (qi, q) in roots_depths.iter().enumerate() {
                    if pi == qi {
                        continue;
                    }
                    let entry = graph.entry(q.0).or_default().entry(p.0).or_default();
                    if entry.connector.is_none() || entry.cost.0 > q.1 {
                        if entry.connector.is_none() {
                            entry.cost.1 = next_id;
                            next_id += 1;
                        }
                        entry.cost.0 = q.1;
                        entry.connector = Some(*value);
                    }
                }
            }
        }
    }

    fn use_operand_group(&self, op: &pdl::OperationOp<'a>, index: u32) -> bool {
        op.operand_values[..=index as usize].iter().any(|v| is_range(self.ty(*v)))
    }

    /// `visitUpward`
    fn visit_upward(&mut self, list: &mut Vec<Positional>, at: OpIndex, pos: &mut PosId, root_id: u32) {
        let value = at.parent.expect("missing parent");
        if let Some(op) = self.def::<pdl::OperationOp>(value).cloned() {
            let users = self.preds.users(*pos, true);
            let foreach = self.preds.for_each(users, root_id);
            let op_pos = self.preds.op_of(foreach);
            let operand_pos = match at.index {
                None => self.preds.all_operands(op_pos),
                Some(i) if self.use_operand_group(&op, i) => {
                    let variadic = is_range(self.ty(op.operand_values[i as usize]));
                    self.preds.operand_group(op_pos, Some(i), variadic)
                }
                Some(i) => self.preds.operand(op_pos, i),
            };
            let p = self.preds.equal_to(*pos);
            Self::push(list, operand_pos, p);
            self.inputs.insert(value, op_pos);
            self.operation_tree(list, value, op_pos, at.index);
            *pos = op_pos;
        } else if self.def::<pdl::ResultOp>(value).is_some() {
            *pos = self.preds.result(*pos, at.index.unwrap_or(0));
            self.inputs.entry(value).or_insert(*pos);
        } else if self.def::<pdl::ResultsOp>(value).is_some() {
            let variadic = is_range(self.ty(value));
            *pos = match at.index {
                Some(_) => self.preds.result_group(*pos, at.index, variadic),
                None => self.preds.all_results(*pos),
            };
            self.inputs.entry(value).or_insert(*pos);
        }
    }

    /// `buildPredicateList`: the predicates of `pattern`, and its root
    fn predicate_list(&mut self, pattern: OpId, list: &mut Vec<Positional>) -> ValueId {
        let roots = self.detect_roots(pattern);
        let mut graph = Graph::new();
        let mut parent_maps = BTreeMap::new();
        self.cost_graph(&roots, &mut graph, &mut parent_maps);
        let mut best_root = self.rewriter_root(pattern);
        let best_edges;
        match best_root {
            None => {
                let mut best: Option<(u32, Vec<(ValueId, Option<ValueId>)>)> = None;
                for &root in &roots {
                    let mut solver = OptimalBranching::new(graph.clone(), root);
                    let cost = solver.solve();
                    if best.as_ref().is_none_or(|(c, _)| *c > cost) {
                        best = Some((cost, solver.pre_order(&roots)));
                        best_root = Some(root);
                    }
                }
                best_edges = best.map(|(_, e)| e).unwrap_or_default();
            }
            Some(root) => {
                let mut solver = OptimalBranching::new(graph.clone(), root);
                solver.solve();
                best_edges = solver.pre_order(&roots);
            }
        }
        let best_root = best_root.expect("a pattern with no root");
        let root = self.preds.root();
        self.tree(list, best_root, root);
        for (i, (target, source)) in best_edges.iter().enumerate() {
            if self.inputs.contains_key(target) {
                continue;
            }
            let connector = source.and_then(|s| graph.get(target)?.get(&s)?.connector).expect("invalid edge");
            let parent_map = parent_maps.get(target).cloned().unwrap_or_default();
            let mut pos = self.inputs[&connector];
            let mut value = connector;
            while value != *target {
                let at = parent_map[&value];
                self.visit_upward(list, at, &mut pos, i as u32);
                value = at.parent.expect("missing parent");
            }
        }
        let ops = self.pattern_ops(pattern);
        self.non_tree(list, &ops);
        best_root
    }
}

/// `OrderedPredicate`
struct Ordered {
    pos: PosId,
    question: QualId,
    primary: u32,
    secondary: u32,
    id: u32,
    answers: Vec<(OpId, QualId)>,
}

struct OrderedList {
    pattern: OpId,
    root: ValueId,
    predicates: BTreeSet<usize>,
}

/// `dependsOn`: whether `b` uses the results of the constraint `a` asks
fn depends_on(preds: &Preds<'_>, a: &Ordered, b: &Ordered) -> bool {
    let Qual::Constraint { .. } = preds.quals[a.question] else { return false };
    let on_a = |p: PosId| matches!(preds.pos[p], Pos::ConstraintResult { question, .. } if question == a.question);
    match &preds.quals[b.question] {
        Qual::Constraint { args, .. } => args.iter().any(|p| on_a(*p)),
        Qual::EqualTo(p) => on_a(b.pos) || on_a(*p),
        _ => on_a(b.pos),
    }
}

fn child<'n>(node: &'n mut Node, answer: QualId) -> &'n mut Option<Box<Node>> {
    let NodeKind::Switch { children } = &mut node.kind else { unreachable!("expected a switch") };
    let at = match children.iter().position(|(a, _)| *a == answer) {
        Some(at) => at,
        None => {
            children.push((answer, None));
            children.len() - 1
        }
    };
    &mut children[at].1
}

fn propagate(node: &mut Option<Box<Node>>, list: &OrderedList, ordered: &[usize], preds: &[Ordered], current: usize) {
    if current == ordered.len() {
        let failure = node.take();
        *node = Some(Box::new(Node { kind: NodeKind::Success { pattern: list.pattern, root: list.root }, pos: None, question: None, failure }));
        return;
    }
    let p = &preds[ordered[current]];
    if !list.predicates.contains(&ordered[current]) {
        return propagate(node, list, ordered, preds, current + 1);
    }
    let answer = p.answers.iter().find(|(o, _)| *o == list.pattern).map(|(_, a)| *a).expect("expected pattern to exist in predicate");
    match node {
        None => {
            *node = Some(Box::new(Node { kind: NodeKind::Switch { children: Vec::new() }, pos: Some(p.pos), question: Some(p.question), failure: None }));
            let n = node.as_deref_mut().expect("just made");
            propagate(child(n, answer), list, ordered, preds, current + 1);
        }
        Some(n) if n.pos == Some(p.pos) && n.question == Some(p.question) => {
            propagate(child(n, answer), list, ordered, preds, current + 1);
        }
        Some(n) => propagate(&mut n.failure, list, ordered, preds, current),
    }
}

/// `foldSwitchToBool`
fn fold_switch_to_bool(node: &mut Option<Box<Node>>) {
    let Some(n) = node else { return };
    match &mut n.kind {
        NodeKind::Switch { children } => {
            for (_, c) in children.iter_mut() {
                fold_switch_to_bool(c);
            }
            if children.len() == 1 {
                let (answer, success) = children.pop().expect("one child");
                n.kind = NodeKind::Bool { answer, success };
            }
        }
        NodeKind::Bool { success, .. } => fold_switch_to_bool(success),
        _ => {}
    }
    fold_switch_to_bool(&mut n.failure);
}

fn insert_exit(mut root: &mut Option<Box<Node>>) {
    while let Some(n) = root {
        root = &mut n.failure;
    }
    *root = Some(Box::new(Node { kind: NodeKind::Exit, pos: None, question: None, failure: None }));
}

/// `MatcherNode::generateMatcherTree` over the `pdl.pattern`s `patterns`
pub fn matcher_tree(b: &mut Builder<'_, '_>, patterns: &[OpId]) -> Box<Node> {
    let mut lists_in: Vec<(OpId, ValueId, Vec<Positional>)> = Vec::new();
    for &p in patterns {
        let mut list = Vec::new();
        let root = b.predicate_list(p, &mut list);
        lists_in.push((p, root, list));
    }
    let mut uniqued: Vec<Ordered> = Vec::new();
    let mut index: BTreeMap<(PosId, QualId), usize> = BTreeMap::new();
    for (pattern, _, list) in &lists_in {
        for pr in list {
            let at = *index.entry((pr.pos, pr.question)).or_insert_with(|| {
                uniqued.push(Ordered { pos: pr.pos, question: pr.question, primary: 0, secondary: 0, id: uniqued.len() as u32, answers: Vec::new() });
                uniqued.len() - 1
            });
            let o = &mut uniqued[at];
            if !o.answers.iter().any(|(x, _)| x == pattern) {
                o.answers.push((*pattern, pr.answer));
            }
        }
    }
    let mut lists: Vec<OrderedList> = Vec::new();
    for (pattern, root, list) in &lists_in {
        let mut l = OrderedList { pattern: *pattern, root: *root, predicates: BTreeSet::new() };
        for pr in list {
            let at = index[&(pr.pos, pr.question)];
            l.predicates.insert(at);
            uniqued[at].primary += 1;
        }
        lists.push(l);
    }
    for l in &lists {
        let total: u32 = l.predicates.iter().map(|p| uniqued[*p].primary * uniqued[*p].primary).sum();
        for p in &l.predicates {
            uniqued[*p].secondary += total;
        }
    }
    let preds = &b.preds;
    let mut ordered: Vec<usize> = (0..uniqued.len()).collect();
    ordered.sort_by(|l, r| {
        let (l, r) = (&uniqued[*l], &uniqued[*r]);
        let key = |o: &Ordered| (preds.depth(o.pos), preds.pos[o.pos].kind(), preds.quals[o.question].kind(), o.id);
        r.primary.cmp(&l.primary).then(r.secondary.cmp(&l.secondary)).then(key(l).cmp(&key(r)))
    });
    // stableTopologicalSort
    let mut begin = 0;
    while begin < ordered.len() {
        let rest = &ordered[begin..];
        let first: BTreeSet<usize> = rest.iter().copied().filter(|i| !rest.iter().any(|b| depends_on(preds, &uniqued[*b], &uniqued[*i]))).collect();
        assert!(!first.is_empty(), "not a partial ordering");
        let (mut a, c): (Vec<usize>, Vec<usize>) = rest.iter().partition(|i| first.contains(i));
        let n = a.len();
        a.extend(c);
        ordered[begin..].copy_from_slice(&a);
        begin += n;
    }
    let mut root: Option<Box<Node>> = None;
    for l in &lists {
        propagate(&mut root, l, &ordered, &uniqued, 0);
    }
    fold_switch_to_bool(&mut root);
    insert_exit(&mut root);
    root.expect("an exit node at least")
}
