//! `inline` (upstream `InlinerPass.cpp`, `Inliner.cpp`, `InliningUtils.cpp`): the call graph's
//! SCCs bottom-up, each simplified by the default pipeline and its calls inlined where the
//! dialects allow it (each dialect's answers: [`DialectRewrites`](crate::DialectRewrites)'s
//! inliner methods), the callables left with no use erased.
//!
//! Of the options, `default-pipeline` takes `canonicalize` or nothing (any other pipeline, and
//! `op-pipelines`, wait on running a pipeline of a pass set from inside a pass).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{At, Attribute, BlockId, Error, Mapping, OpId, RegionId, Str, ValueId, SSA};
use mlirformat::{CallOpInterfaceOps, CallableOpInterfaceOps, Callable, Visibility};
use moremath::Executor;

use crate::analysis::is_memory_effect_free;
use crate::pass::{Options, Pass};
use crate::rewrite::{DialectList, InlinerAnswer, InlinerAsk, Rewriter, Rewrites};
use crate::symbols::{is_symbol, is_symbol_table, lookup_path, symbol_uses, visibility};
use crate::transforms::Canonicalizer;

/// What the inliner needs of a registry: its dialects' answers, its calls and callables
pub trait InlineRegistry<'a>: Rewrites<'a> + CallOpInterfaceOps<'a> + CallableOpInterfaceOps<'a> {}

impl<'a, O: Rewrites<'a> + CallOpInterfaceOps<'a> + CallableOpInterfaceOps<'a>> InlineRegistry<'a> for O {}

/// `inline`
pub struct Inliner;

impl<'a, O: InlineRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for Inliner {
    const NAME: &'static str = "inline";
    const OPTIONS: &'static [&'static str] = &["default-pipeline", "op-pipelines", "max-iterations", "inlining-threshold"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, o: &Options<'_>, x: &X) -> Result<(), Error> {
        if !is_symbol_table(ssa, op) {
            return Err(Error(format!("'{}' op  was scheduled to run under the inliner, but does not define a symbol table", ssa.name(op))));
        }
        let canonicalize = match o.get("default-pipeline").unwrap_or("canonicalize") {
            "canonicalize" => true,
            "" => false,
            p => return Err(Error(format!("inline: default-pipeline `{p}` not supported (only `canonicalize`)"))),
        };
        if !o.list("op-pipelines").is_empty() {
            return Err(Error("inline: op-pipelines not supported".into()));
        }
        let config = Config { max_iterations: o.value::<u64>("max-iterations", 4)?, threshold: o.value::<u64>("inlining-threshold", u64::from(u32::MAX))? };
        let none = Options::try_from("")?;
        let cg = CallGraph::new(ssa, op);
        let mut uses = UseList::new(ssa, &cg, op);
        let mut iter = SccIter::new(&cg);
        let mut dead = Vec::new();
        while !iter.at_end() {
            let mut scc = iter.current.clone();
            iter.next_scc(&cg);
            for k in 0..config.max_iterations.max(1) {
                // the callables of the SCC with no nested callable, isolated from above, are
                // simplified before inlining into them
                let visited: Vec<(usize, OpId)> = scc
                    .iter()
                    .filter_map(|&n| {
                        let region = cg.nodes[n].region?;
                        let callable = ssa.region_parent(region)?;
                        let leaf = !cg.nodes[n].edges.iter().any(|(_, e)| *e == Edge::Child);
                        (leaf && ssa.spec(callable).traits.set.is_isolated_from_above).then_some((n, callable))
                    })
                    .collect();
                if canonicalize {
                    for &(_, callable) in &visited {
                        <Canonicalizer as Pass<'a, O, X>>::run(ssa, callable, &none, x)?;
                    }
                }
                for (n, _) in visited {
                    uses.recompute(ssa, &cg, n);
                }
                if !config.inline_calls(ssa, &cg, &mut uses, &mut scc, &mut iter, &mut dead) || k + 1 >= config.max_iterations {
                    break;
                }
            }
        }
        for n in dead {
            let callable = cg.nodes[n].region.and_then(|r| ssa.region_parent(r));
            if let Some(c) = callable.filter(|c| ssa.parent_block(*c).is_some()) {
                ssa.erase(c);
            }
        }
        Ok(())
    }
}

/// `ask` answered by the dialect of its op, at insertion point `at`
fn ask<'a, O: Rewrites<'a>>(ssa: &mut SSA<'a, O>, at: Option<At>, ask: InlinerAsk<'_, 'a>) -> Option<InlinerAnswer> {
    let mut rw = Rewriter::new(ssa);
    if let Some(at) = at {
        rw.set_insertion(at);
    }
    <O as Rewrites<'a>>::Dialects::inliner(&mut rw, ask)
}

/// A yes-or-no question of a dialect: no where the op's dialect has no answer
fn ask_bool<'a, O: Rewrites<'a>>(ssa: &mut SSA<'a, O>, q: InlinerAsk<'_, 'a>) -> bool {
    matches!(ask(ssa, None, q), Some(InlinerAnswer::Bool(true)))
}

fn ask_value<'a, O: Rewrites<'a>>(ssa: &mut SSA<'a, O>, at: At, q: InlinerAsk<'_, 'a>, value: ValueId) -> ValueId {
    match ask(ssa, Some(at), q) {
        Some(InlinerAnswer::Value(v)) => v,
        _ => value,
    }
}

// ---- the call graph (upstream `CallGraph`) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
    Abstract,
    Call,
    Child,
}

/// A callable's region (none: the external node or the unknown callee) and what it calls or
/// holds
struct Node {
    region: Option<RegionId>,
    edges: Vec<(usize, Edge)>,
}

struct CallGraph {
    nodes: Vec<Node>,
    by_region: BTreeMap<RegionId, usize>,
}

const EXTERNAL: usize = 0;
const UNKNOWN: usize = 1;

/// The ops of the regions of `op`
fn children<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> Vec<OpId> {
    ssa.regions(op).iter().flat_map(|r| ssa.blocks(*r)).flat_map(|b| ssa.block_ops(*b)).collect()
}

/// The region of callable `op` (none: not callable, or a declaration)
fn callable_region<'a, O: InlineRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<RegionId> {
    mlirformat::callable(ssa, op)?.region
}

impl CallGraph {
    fn new<'a, O: InlineRegistry<'a>>(ssa: &SSA<'a, O>, root: OpId) -> Self {
        let mut cg = Self { nodes: vec![Node { region: None, edges: Vec::new() }, Node { region: None, edges: Vec::new() }], by_region: BTreeMap::new() };
        cg.compute(ssa, root, None, false);
        cg.compute(ssa, root, None, true);
        cg
    }

    fn add_edge(&mut self, from: usize, to: usize, kind: Edge) {
        if !self.nodes[from].edges.contains(&(to, kind)) {
            self.nodes[from].edges.push((to, kind));
        }
    }

    fn node_for(&mut self, region: RegionId, parent: Option<usize>) -> usize {
        if let Some(n) = self.by_region.get(&region) {
            return *n;
        }
        let n = self.nodes.len();
        self.nodes.push(Node { region: Some(region), edges: Vec::new() });
        self.by_region.insert(region, n);
        match parent {
            Some(p) => self.add_edge(p, n, Edge::Child),
            None => self.add_edge(EXTERNAL, n, Edge::Abstract),
        }
        n
    }

    /// The nodes of the callables in `op` (first pass), then the edges of its calls (`resolve`)
    fn compute<'a, O: InlineRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, op: OpId, mut parent: Option<usize>, resolve: bool) {
        if mlirformat::call(ssa, op).is_some() {
            if resolve && let Some(p) = parent {
                let target = self.resolve(ssa, op);
                self.add_edge(p, target, Edge::Call);
            }
            return;
        }
        if let Some(c) = mlirformat::callable(ssa, op) {
            match c.region {
                Some(r) => parent = Some(self.node_for(r, parent)),
                None => return,
            }
        }
        for o in children(ssa, op) {
            self.compute(ssa, o, parent, resolve);
        }
    }

    /// The node call `call` calls: the unknown one where it does not resolve to a callable here
    fn resolve<'a, O: InlineRegistry<'a>>(&self, ssa: &SSA<'a, O>, call: OpId) -> usize {
        let callable = mlirformat::call(ssa, call).and_then(|c| c.resolved);
        callable.and_then(|c| callable_region(ssa, c)).and_then(|r| self.by_region.get(&r).copied()).unwrap_or(UNKNOWN)
    }

    fn external(&self, n: usize) -> bool {
        self.nodes[n].region.is_none()
    }

    /// The node of the callable nearest around region `r`
    fn enclosing<O: mlircontext::Registry>(&self, ssa: &SSA<'_, O>, mut r: RegionId) -> Option<usize> {
        loop {
            if let Some(n) = self.by_region.get(&r) {
                return Some(*n);
            }
            let op = ssa.region_parent(r)?;
            r = ssa.block_parent(ssa.parent_block(op)?)?;
        }
    }
}

/// Tarjan's SCCs of the call graph from the external node, callees before callers (upstream
/// `CallGraphSCCIterator`)
struct SccIter {
    visit_num: u32,
    numbers: BTreeMap<usize, u32>,
    scc_stack: Vec<usize>,
    visit_stack: Vec<(usize, usize, u32)>,
    current: Vec<usize>,
}

impl SccIter {
    fn new(cg: &CallGraph) -> Self {
        let mut it = Self { visit_num: 0, numbers: BTreeMap::new(), scc_stack: Vec::new(), visit_stack: Vec::new(), current: Vec::new() };
        it.visit_one(EXTERNAL);
        it.next_scc(cg);
        it
    }

    fn visit_one(&mut self, n: usize) {
        self.visit_num += 1;
        self.numbers.insert(n, self.visit_num);
        self.scc_stack.push(n);
        self.visit_stack.push((n, 0, self.visit_num));
    }

    fn visit_children(&mut self, cg: &CallGraph) {
        loop {
            let top = self.visit_stack.len() - 1;
            let (n, next, _) = self.visit_stack[top];
            let Some(&(child, _)) = cg.nodes[n].edges.get(next) else { return };
            self.visit_stack[top].1 += 1;
            match self.numbers.get(&child) {
                None => self.visit_one(child),
                Some(&num) => {
                    if self.visit_stack[top].2 > num {
                        self.visit_stack[top].2 = num;
                    }
                }
            }
        }
    }

    fn next_scc(&mut self, cg: &CallGraph) {
        self.current.clear();
        while !self.visit_stack.is_empty() {
            self.visit_children(cg);
            let (n, _, min) = self.visit_stack.pop().expect("a node");
            if let Some(top) = self.visit_stack.last_mut()
                && top.2 > min
            {
                top.2 = min;
            }
            if Some(&min) != self.numbers.get(&n) {
                continue;
            }
            loop {
                let m = self.scc_stack.pop().expect("an SCC node");
                self.numbers.insert(m, u32::MAX);
                self.current.push(m);
                if m == n {
                    return;
                }
            }
        }
    }

    fn at_end(&self) -> bool {
        self.current.is_empty()
    }

    fn forget(&mut self, n: usize) {
        self.numbers.remove(&n);
    }
}

// ---- the uses of the discardable callables (upstream `CGUseList`) ----

#[derive(Default)]
struct UseList {
    /// The callables that may be erased once unused, and how many uses they have
    discardable: BTreeMap<usize, i64>,
    /// Of each node, the discardable callables its op refers to itself, and those the ops in it
    /// refer to (how many times)
    uses: BTreeMap<usize, (BTreeSet<usize>, BTreeMap<usize, i64>)>,
}

/// The symbol `path` names from `from`: looked up from the nearest symbol table around it
fn lookup_nearest<'a, O: InlineRegistry<'a>>(ssa: &SSA<'a, O>, from: OpId, path: &[Str<'a>]) -> Option<OpId> {
    let table = core::iter::once(from).chain(ssa.ancestors(from)).find(|o| is_symbol_table(ssa, *o))?;
    lookup_path(ssa, table, path)?.last().copied()
}

/// `f(node, user)` for each callable node `op`'s symbol uses refer to
fn referenced_nodes<'a, O: InlineRegistry<'a>>(ssa: &SSA<'a, O>, cg: &CallGraph, op: OpId, resolved: &mut BTreeMap<Vec<String>, Option<usize>>, f: &mut dyn FnMut(usize, OpId)) {
    let table = ssa.parent_op(op);
    for u in symbol_uses(ssa, op) {
        let key: Vec<String> = u.path.iter().map(|s| String::from(&**s)).collect();
        let node = *resolved.entry(key).or_insert_with(|| {
            let sym = table.and_then(|t| lookup_nearest(ssa, t, &u.path))?;
            callable_region(ssa, sym).and_then(|r| cg.by_region.get(&r).copied())
        });
        if let Some(n) = node {
            f(n, u.user);
        }
    }
}

impl UseList {
    fn new<'a, O: InlineRegistry<'a>>(ssa: &SSA<'a, O>, cg: &CallGraph, root: OpId) -> Self {
        let mut ul = Self::default();
        let mut live = BTreeMap::new();
        let mut tables = Vec::new();
        Self::symbol_tables(ssa, root, ssa.parent_block(root).is_none_or(|b| ssa.block_parent(b).is_none()), &mut tables);
        for (table, visible) in tables {
            for op in children(ssa, table) {
                if let Some(n) = callable_region(ssa, op).and_then(|r| cg.by_region.get(&r).copied()) {
                    let vis = visibility(ssa, op);
                    if is_symbol(ssa, op) && (visible || vis == Visibility::Private) && vis != Visibility::Public {
                        ul.discardable.entry(n).or_insert(0);
                    }
                    continue;
                }
                referenced_nodes(ssa, cg, op, &mut live, &mut |_, _| {});
            }
        }
        for n in live.into_values().flatten() {
            ul.discardable.remove(&n);
        }
        for n in 2..cg.nodes.len() {
            ul.recompute(ssa, cg, n);
        }
        ul
    }

    /// The symbol tables in `op`, inner first, each with whether all its uses are known
    fn symbol_tables<'a, O: InlineRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, mut visible: bool, out: &mut Vec<(OpId, bool)>) {
        let table = is_symbol_table(ssa, op);
        if table {
            visible |= !is_symbol(ssa, op) || visibility(ssa, op) == Visibility::Private;
        } else {
            visible = true;
        }
        for c in children(ssa, op) {
            Self::symbol_tables(ssa, c, visible, out);
        }
        if table {
            out.push((op, visible));
        }
    }

    fn decrement(&mut self, n: usize) {
        if let Some((top, inner)) = self.uses.get(&n) {
            for t in top.clone() {
                *self.discardable.entry(t).or_default() -= 1;
            }
            for (t, c) in inner.clone() {
                *self.discardable.entry(t).or_default() -= c;
            }
        }
    }

    fn recompute<'a, O: InlineRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, cg: &CallGraph, n: usize) {
        let Some(op) = cg.nodes[n].region.and_then(|r| ssa.region_parent(r)) else { return };
        self.decrement(n);
        let (mut top, mut inner) = (BTreeSet::new(), BTreeMap::new());
        let discardable = &mut self.discardable;
        referenced_nodes(ssa, cg, op, &mut BTreeMap::new(), &mut |r, user| {
            let Some(c) = discardable.get_mut(&r) else { return };
            if user != op {
                *inner.entry(r).or_insert(0) += 1;
            } else if !top.insert(r) {
                return;
            }
            *c += 1;
        });
        self.uses.insert(n, (top, inner));
    }

    fn drop_call<'a, O: InlineRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, cg: &CallGraph, user: usize, call: OpId) {
        let (uses, discardable) = (&mut self.uses, &mut self.discardable);
        let inner = &mut uses.entry(user).or_default().1;
        referenced_nodes(ssa, cg, call, &mut BTreeMap::new(), &mut |r, _| {
            if let Some(c) = inner.get_mut(&r) {
                *c -= 1;
                *discardable.entry(r).or_default() -= 1;
            }
        });
    }

    fn erase(&mut self, cg: &CallGraph, n: usize) {
        for (c, k) in &cg.nodes[n].edges {
            if *k == Edge::Child {
                self.erase(cg, *c);
            }
        }
        self.decrement(n);
        self.uses.remove(&n);
        self.discardable.remove(&n);
    }

    fn merge(&mut self, from: usize, into: usize) {
        let inner = self.uses.entry(from).or_default().1.clone();
        for (t, c) in inner {
            *self.uses.entry(into).or_default().1.entry(t).or_insert(0) += c;
            *self.discardable.entry(t).or_default() += c;
        }
    }

    /// Whether node `n` has exactly `uses` uses (a callable not a symbol: by its results, when
    /// it has no effect)
    fn has_uses<'a, O: InlineRegistry<'a>>(&self, ssa: &SSA<'a, O>, cg: &CallGraph, n: usize, uses: i64) -> bool {
        let Some(op) = cg.nodes[n].region.and_then(|r| ssa.region_parent(r)) else { return false };
        if !is_symbol(ssa, op) {
            let count: usize = ssa.results(op).iter().map(|r| ssa.uses(*r).len()).sum();
            return is_memory_effect_free(ssa, op) && count as i64 == uses;
        }
        self.discardable.get(&n) == Some(&uses)
    }
}

// ---- inlining ----

#[derive(Clone, Copy)]
struct Call {
    call: OpId,
    source: usize,
    target: usize,
}

struct Config {
    max_iterations: u64,
    threshold: u64,
}

impl Config {
    /// The calls in `blocks` of node `source` to callables here (into nested callables too
    /// where `nested`)
    fn collect_calls<'a, O: InlineRegistry<'a>>(ssa: &SSA<'a, O>, cg: &CallGraph, blocks: &[BlockId], source: usize, nested: bool, calls: &mut Vec<Call>) {
        let mut work: Vec<(BlockId, usize)> = blocks.iter().map(|b| (*b, source)).collect();
        while let Some((b, source)) = work.pop() {
            for op in ssa.block_ops(b) {
                if let Some(c) = mlirformat::call(ssa, op) {
                    if matches!(&c.callee, Callable::Symbol(p) if p.len() != 1) {
                        continue;
                    }
                    let target = cg.resolve(ssa, op);
                    if !cg.external(target) {
                        calls.push(Call { call: op, source, target });
                    }
                    continue;
                }
                for r in ssa.regions(op) {
                    let node = cg.by_region.get(r).copied();
                    if nested || node.is_none() {
                        let n = node.unwrap_or(source);
                        work.extend(ssa.blocks(*r).iter().map(|b| (*b, n)));
                    }
                }
            }
        }
    }

    fn should_inline<'a, O: InlineRegistry<'a>>(&self, ssa: &SSA<'a, O>, cg: &CallGraph, c: Call) -> bool {
        if ssa.spec(c.call).traits.set.is_terminator {
            return false;
        }
        if cg.nodes[c.target].edges.iter().any(|(t, _)| *t == c.target || *t == c.source) {
            return false;
        }
        let Some(region) = cg.nodes[c.target].region else { return false };
        // not into the callable itself
        let Some(callee) = ssa.region_parent(region) else { return false };
        if ssa.ancestors(c.call).any(|o| o == callee) {
            return false;
        }
        let Some(caller) = ssa.parent_op(c.call) else { return false };
        let same_kind = core::ptr::eq(ssa.spec(callee), ssa.spec(caller));
        if ssa.blocks(region).len() > 1 && !same_kind && ssa.spec(caller).traits.set.single_block {
            return false;
        }
        self.profitable(ssa, cg, c)
    }

    fn profitable<'a, O: InlineRegistry<'a>>(&self, ssa: &SSA<'a, O>, cg: &CallGraph, c: Call) -> bool {
        if self.threshold == 0 {
            return false;
        }
        if self.threshold == u64::from(u32::MAX) {
            return true;
        }
        let count = |n: usize| -> u64 {
            let Some(r) = cg.nodes[n].region else { return 0 };
            ssa.blocks(r).iter().flat_map(|b| ssa.block_ops(*b)).map(|o| ssa.preorder(o).count() as u64).sum()
        };
        let caller = count(c.source);
        caller == 0 || count(c.target) * 100 / caller <= self.threshold
    }

    fn inline_calls<'a, O: InlineRegistry<'a>>(&self, ssa: &mut SSA<'a, O>, cg: &CallGraph, uses: &mut UseList, scc: &mut Vec<usize>, iter: &mut SccIter, dead: &mut Vec<usize>) -> bool {
        let mut calls = Vec::new();
        let mut dead_here: Vec<usize> = Vec::new();
        for &n in scc.iter() {
            let Some(region) = cg.nodes[n].region else { continue };
            if uses.has_uses(ssa, cg, n, 0) {
                if !dead_here.contains(&n) {
                    dead_here.push(n);
                }
            } else {
                let blocks = ssa.blocks(region).to_vec();
                Self::collect_calls(ssa, cg, &blocks, n, false, &mut calls);
            }
        }
        // what was inlined to reach each call: (callee, the history before)
        let mut history: Vec<(usize, Option<usize>)> = Vec::new();
        let mut call_history: Vec<Option<usize>> = vec![None; calls.len()];
        let mut any = false;
        let mut i = 0;
        while i < calls.len() {
            let c = calls[i];
            let hid = call_history[i];
            i += 1;
            if dead_here.contains(&c.source) {
                continue;
            }
            let mut h = hid;
            let mut in_history = false;
            while let Some(k) = h {
                if history[k].0 == c.target {
                    in_history = true;
                    break;
                }
                h = history[k].1;
            }
            if in_history || !self.should_inline(ssa, cg, c) {
                continue;
            }
            let in_place = uses.has_uses(ssa, cg, c.target, 1);
            if !inline_call(ssa, cg, c, !in_place, &mut calls) {
                continue;
            }
            any = true;
            let new_id = history.len();
            history.push((c.target, hid));
            call_history.resize(calls.len(), Some(new_id));
            uses.drop_call(ssa, cg, c.source, c.call);
            uses.merge(c.target, c.source);
            ssa.erase(c.call);
            if in_place {
                uses.erase(cg, c.target);
                if !dead_here.contains(&c.target) {
                    dead_here.push(c.target);
                }
            }
        }
        for n in dead_here {
            if let Some(p) = scc.iter().position(|x| *x == n) {
                scc.remove(p);
                iter.forget(n);
            }
            if !dead.contains(&n) {
                dead.push(n);
            }
        }
        any
    }
}

/// The location of an op inlined from `callee` at a call at `caller`: `callsite(callee at
/// caller)`, a callsite chain of the callee's kept in order
fn stack_location(callee: &str, caller: &str) -> String {
    let mut stack = Vec::new();
    let mut last = String::from(callee);
    while let Some((c, rest)) = split_callsite(&last) {
        stack.push(c);
        last = rest;
    }
    let mut loc = format!("callsite({last} at {caller})");
    for c in stack.into_iter().rev() {
        loc = format!("callsite({c} at {loc})");
    }
    loc
}

fn split_callsite(loc: &str) -> Option<(String, String)> {
    let inner = loc.strip_prefix("callsite(")?.strip_suffix(')')?;
    let (mut depth, mut quote) = (0i32, false);
    for (i, c) in inner.bytes().enumerate() {
        match c {
            b'"' => quote = !quote,
            b'(' | b'<' | b'[' if !quote => depth += 1,
            b')' | b'>' | b']' if !quote => depth -= 1,
            b' ' if !quote && depth == 0 && inner[i..].starts_with(" at ") => return Some((String::from(&inner[..i]), String::from(&inner[i + 4..]))),
            _ => {}
        }
    }
    None
}

/// Whether every op of `src` (and of their regions the dialect wants looked at) may be inlined
/// into `dest`
fn legal_ops<'a, O: InlineRegistry<'a>>(ssa: &mut SSA<'a, O>, src: RegionId, dest: RegionId, would_be_cloned: bool) -> bool {
    let ops: Vec<OpId> = ssa.blocks(src).iter().flat_map(|b| ssa.block_ops(*b)).collect();
    ops.into_iter().all(|op| {
        ask_bool(ssa, InlinerAsk::LegalOp { op, dest, would_be_cloned })
            && (!ask_bool(ssa, InlinerAsk::AnalyzeRecursively { op }) || ssa.regions(op).to_vec().into_iter().all(|r| legal_ops(ssa, r, dest, would_be_cloned)))
    })
}

/// The `k`th of an array attribute of argument or result attributes
fn nth_attr<'b, 'a>(attrs: &'b Attribute<'a>, k: usize) -> Option<&'b Attribute<'a>> {
    match attrs {
        Attribute::Array(a) => a.get(k),
        _ => None,
    }
}

/// Inlines call `c`'s callee at the call (a copy of its region where `clone`, else its region
/// itself), the calls inlined with it added to `calls`; whether it did (it leaves the call, now
/// with no use, to its caller)
fn inline_call<'a, O: InlineRegistry<'a>>(ssa: &mut SSA<'a, O>, cg: &CallGraph, c: Call, clone: bool, calls: &mut Vec<Call>) -> bool {
    let call = c.call;
    let Some(src) = cg.nodes[c.target].region else { return false };
    let Some(callable) = ssa.region_parent(src) else { return false };
    let Some(parts) = mlirformat::callable(ssa, callable) else { return false };
    let Some(call_parts) = mlirformat::call(ssa, call) else { return false };
    let Some(&entry) = ssa.blocks(src).first() else { return false };
    let result_types = parts.results.clone();
    let operands: Vec<ValueId> = call_parts.args.iter().map(|&(o, i)| ssa.operand(o, i)).collect();
    let results = ssa.results(call).to_vec();
    if operands.len() != ssa.args(entry).len() || results.len() != result_types.len() {
        return false;
    }
    let Some(block) = ssa.parent_block(call) else { return false };
    let Some(region) = ssa.block_parent(block) else { return false };
    let loc = ssa.loc(call).cloned();
    let mut casts: Vec<OpId> = Vec::new();
    let cleanup = |ssa: &mut SSA<'a, O>, casts: &[OpId]| {
        for &c in casts {
            let (r, o) = (ssa.result(c, 0), ssa.operand(c, 0));
            ssa.replace_all_uses(r, o);
            ssa.erase(c);
        }
        false
    };
    // the call's operands, converted to the callable's argument types
    let mut values = Vec::new();
    for (arg, mut v) in ssa.args(entry).to_vec().into_iter().zip(operands) {
        let ty = ssa.value_type(arg).clone();
        if *ssa.value_type(v) != ty {
            match ask(ssa, Some(At::Before(call)), InlinerAsk::CallConversion { call, input: v, ty: &ty, loc: loc.clone() }) {
                Some(InlinerAnswer::Op(Some(cast))) => {
                    casts.push(cast);
                    v = ssa.result(cast, 0);
                }
                _ => return cleanup(ssa, &casts),
            }
        }
        values.push(v);
    }
    // the callable's results, converted to the call's result types
    for (r, ty) in results.iter().zip(&result_types) {
        if ssa.value_type(*r) == ty {
            continue;
        }
        let rty = ssa.value_type(*r).clone();
        let Some(InlinerAnswer::Op(Some(cast))) = ask(ssa, Some(At::After(call)), InlinerAsk::CallConversion { call, input: *r, ty: &rty, loc: loc.clone() }) else { return cleanup(ssa, &casts) };
        casts.push(cast);
        let cr = ssa.result(cast, 0);
        ssa.replace_uses_if(*r, cr, |u| u.op != cast);
    }
    if !ask_bool(ssa, InlinerAsk::LegalCall { call, callable, would_be_cloned: clone }) || !ask_bool(ssa, InlinerAsk::LegalRegion { dest: region, src, would_be_cloned: clone }) || !legal_ops(ssa, src, region, clone) {
        return cleanup(ssa, &casts);
    }
    // the arguments as the callable's dialect takes them, after the call
    let arg_attrs = parts.arg_attrs.clone();
    for (k, v) in values.iter_mut().enumerate() {
        *v = ask_value(ssa, At::After(call), InlinerAsk::Argument { call, callable, value: *v, attrs: nth_attr(&arg_attrs, k) }, *v);
    }
    // the ops after the call go to a block of their own, the callee's blocks before it
    let post = match ssa.next_op(call) {
        Some(next) => ssa.split_block(next),
        None => {
            let index = ssa.blocks(region).iter().position(|b| *b == block).expect("a block of its region");
            ssa.insert_block(region, index + 1)
        }
    };
    let at = ssa.blocks(region).iter().position(|b| *b == post).expect("a block of its region");
    let new_blocks: Vec<BlockId> = if clone {
        let copy = ssa.clone_op(callable, &mut Mapping::new());
        let index = ssa.regions(callable).iter().position(|r| *r == src).expect("a region of the callable");
        let from = ssa.region(copy, index);
        let blocks = ssa.blocks(from).to_vec();
        ssa.splice_region(from, region, at);
        ssa.erase(copy);
        blocks
    } else {
        let blocks = ssa.blocks(src).to_vec();
        ssa.splice_region(src, region, at);
        blocks
    };
    let first = new_blocks[0];
    for (arg, v) in ssa.args(first).to_vec().into_iter().zip(&values) {
        ssa.replace_all_uses(arg, *v);
    }
    // the inlined ops' locations: callsites of the call's
    if let Some(call_loc) = loc.as_deref().filter(|l| *l != "unknown") {
        let mut seen: BTreeMap<String, String> = BTreeMap::new();
        let mut remap = |l: Option<&Str<'a>>| -> Str<'a> {
            let l = String::from(l.map_or("unknown", |s| &**s));
            Str::from(seen.entry(l.clone()).or_insert_with(|| stack_location(&l, call_loc)).clone())
        };
        let mut blocks = new_blocks.clone();
        let mut ops = Vec::new();
        for b in &new_blocks {
            for o in ssa.block_ops(*b) {
                ops.extend(ssa.preorder(o));
            }
        }
        for &o in &ops {
            blocks.extend(ssa.regions(o).iter().flat_map(|r| ssa.blocks(*r)));
        }
        for o in ops {
            let l = remap(ssa.loc(o));
            ssa.set_loc(o, Some(l));
        }
        for b in blocks {
            for a in ssa.args(b).to_vec() {
                let l = remap(ssa.value_loc(a));
                ssa.set_value_loc(a, Some(l));
            }
        }
    }
    ask(ssa, None, InlinerAsk::InlinedBlocks { call, blocks: &new_blocks });
    if let Some(n) = cg.enclosing(ssa, region) {
        Config::collect_calls(ssa, cg, &new_blocks, n, true, calls);
    }
    let res_attrs = parts.res_attrs.clone();
    // the results as the callable's dialect gives them, for the uses there were before
    let handle_results = |ssa: &mut SSA<'a, O>, vals: &[ValueId], at: At| {
        for (k, v) in vals.iter().enumerate() {
            let users: Vec<OpId> = ssa.uses(*v).iter().map(|u| u.op).collect();
            let nv = ask_value(ssa, at, InlinerAsk::Result { call, callable, value: *v, attrs: nth_attr(&res_attrs, k) }, *v);
            if nv != *v {
                ssa.replace_uses_if(*v, nv, |u| users.contains(&u.op));
            }
        }
    };
    // upstream: a dialect that does not answer takes the single block fast path
    let single = new_blocks.len() == 1 && !matches!(ask(ssa, None, InlinerAsk::SingleBlock { dest: region, blocks: &new_blocks }), Some(InlinerAnswer::Bool(false)));
    if single {
        let term = ssa.last_op(first).expect("a terminator");
        let vals = ssa.operands(term).to_vec();
        handle_results(ssa, &vals, At::Before(term));
        ask(ssa, Some(At::Before(term)), InlinerAsk::TerminatorValues { op: term, values: &results });
        ssa.erase(term);
        ssa.splice(post, At::End(first));
        ssa.erase_block(post);
    } else {
        for (r, ty) in results.iter().zip(&result_types) {
            let a = ssa.add_arg(post, ty.clone(), loc.clone());
            ssa.replace_all_uses(*r, a);
        }
        let args = ssa.args(post).to_vec();
        handle_results(ssa, &args, At::Start(post));
        for &b in &new_blocks {
            let term = ssa.last_op(b).expect("a terminator");
            ask(ssa, Some(At::Before(term)), InlinerAsk::TerminatorBlock { op: term, new_dest: post });
        }
    }
    ssa.splice(first, At::End(block));
    ssa.erase_block(first);
    true
}
