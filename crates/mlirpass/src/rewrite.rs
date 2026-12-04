//! Pattern rewriting: the rewriter every change of a pass goes through, patterns, and the drivers
//! that apply them (upstream `PatternMatch`, `GreedyPatternRewriteDriver`, `walkAndApplyPatterns`).
//!
//! `SSA` itself takes no callback: what a change touched is recorded here, by the rewriter, and
//! the drivers read it back ([`Rewriter::take_changes`]).

use alloc::vec::Vec;
use mlircontext::{At, BlockId, Contains, Registry, Mapping, OperationState, OpId, RegionId, Str, Type, ValueId, SSA};

use crate::analysis::is_trivially_dead;

/// What a change of the rewriter did to an op
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// The op was made, or moved to where it is now
    Inserted(OpId),
    /// Its operands, successors, attributes or struct changed in place
    Modified(OpId),
    /// The op is gone
    Erased(OpId),
}

/// Every change to the IR in a pass goes through it: it keeps an insertion point and records
/// what each change touched
#[derive(Debug)]
pub struct Rewriter<'r, 'a, O> {
    ssa: &'r mut SSA<'a, O>,
    at: Option<At>,
    changes: Vec<Change>,
}

impl<'r, 'a, O: Registry> Rewriter<'r, 'a, O> {
    pub fn new(ssa: &'r mut SSA<'a, O>) -> Self {
        Self { ssa, at: None, changes: Vec::new() }
    }

    /// The IR, to read
    #[inline]
    pub fn ssa(&self) -> &SSA<'a, O> {
        self.ssa
    }

    /// The changes since the last call, in the order they were made
    pub fn take_changes(&mut self) -> Vec<Change> {
        core::mem::take(&mut self.changes)
    }

    // ---- where new ops go ----

    /// OperationState ops go at `at`, each after the one made before it
    #[inline]
    pub fn set_insertion(&mut self, at: At) {
        self.at = Some(at);
    }

    #[inline]
    pub fn insertion(&self) -> Option<At> {
        self.at
    }

    #[inline]
    pub fn set_before(&mut self, op: OpId) {
        self.at = Some(At::Before(op));
    }

    #[inline]
    pub fn set_after(&mut self, op: OpId) {
        self.at = Some(At::After(op));
    }

    #[inline]
    pub fn set_start(&mut self, block: BlockId) {
        self.at = Some(At::Start(block));
    }

    #[inline]
    pub fn set_end(&mut self, block: BlockId) {
        self.at = Some(At::End(block));
    }

    /// Puts `op` (in no block) at the insertion point
    ///
    /// # Panics
    ///
    /// If there is no insertion point
    pub fn insert(&mut self, op: OpId) -> OpId {
        let at = self.at.expect("the rewriter has no insertion point");
        self.ssa.insert(op, at);
        // the next op goes after this one: `After` and `Start` would otherwise reverse the order
        if matches!(at, At::After(_) | At::Start(_)) {
            self.at = Some(At::After(op));
        }
        self.changes.push(Change::Inserted(op));
        op
    }

    // ---- making ops ----

    /// Makes `op` with `new` at the insertion point
    pub fn create<T>(&mut self, op: T, new: OperationState<'a>) -> OpId
    where
        O: Contains<T>,
    {
        let id = self.ssa.create(op, new);
        self.insert(id)
    }

    /// As [`create`](Self::create), the op already in the set
    pub fn create_op(&mut self, op: O, new: OperationState<'a>) -> OpId {
        let id = self.ssa.create_op(op, new);
        self.insert(id)
    }

    /// Makes `op` with `new` at the insertion point and gives its first result
    ///
    /// # Panics
    ///
    /// If the op has no result
    pub fn put<T>(&mut self, op: T, new: OperationState<'a>) -> ValueId
    where
        O: Contains<T>,
    {
        let id = self.create(op, new);
        self.ssa.result(id, 0)
    }

    /// Adds a block of arguments `types` at the end of `region`
    pub fn create_block(&mut self, region: RegionId, types: &[Type<'a>]) -> BlockId {
        let b = self.ssa.add_block(region);
        for t in types {
            self.ssa.add_arg(b, t.clone(), None);
        }
        b
    }

    /// Copies `op` and everything in it to the insertion point; `map` takes the old values and
    /// blocks to the new ones
    pub fn clone_op(&mut self, op: OpId, map: &mut Mapping) -> OpId {
        let id = self.ssa.clone_op(op, map);
        self.insert(id)
    }

    // ---- changing ops in place ----

    /// The op's struct, if it is a `T`
    #[inline]
    pub fn get<T>(&self, op: OpId) -> Option<&T>
    where
        O: Contains<T>,
    {
        self.ssa.get::<T>(op)
    }

    /// Changes the op's struct if it is a `T`; whether it is
    pub fn update<T>(&mut self, op: OpId, f: impl FnOnce(&mut T)) -> bool
    where
        O: Contains<T>,
    {
        let Some(t) = self.ssa.get_mut::<T>(op) else { return false };
        f(t);
        self.changes.push(Change::Modified(op));
        true
    }

    /// Any change to `op` in place that the methods here do not name (its attributes, its
    /// location, a group of its operands)
    pub fn modify<R>(&mut self, op: OpId, f: impl FnOnce(&mut SSA<'a, O>) -> R) -> R {
        let r = f(self.ssa);
        self.changes.push(Change::Modified(op));
        r
    }

    pub fn set_operand(&mut self, op: OpId, i: usize, v: ValueId) {
        self.ssa.set_operand(op, i, v);
        self.changes.push(Change::Modified(op));
    }

    pub fn set_successor(&mut self, op: OpId, i: usize, b: BlockId) {
        self.ssa.set_successor(op, i, b);
        self.changes.push(Change::Modified(op));
    }

    pub fn set_loc(&mut self, op: OpId, loc: Option<Str<'a>>) {
        self.ssa.set_loc(op, loc);
        self.changes.push(Change::Modified(op));
    }

    // ---- uses ----

    /// Every use of `from` uses `to` instead
    pub fn replace_all_uses(&mut self, from: ValueId, to: ValueId) {
        self.changes.extend(self.ssa.uses(from).iter().map(|u| Change::Modified(u.op)));
        self.ssa.replace_all_uses(from, to);
    }

    /// The uses of `from` that `pick` takes use `to` instead
    pub fn replace_uses_if(&mut self, from: ValueId, to: ValueId, mut pick: impl FnMut(mlircontext::Use) -> bool) {
        let changes = &mut self.changes;
        self.ssa.replace_uses_if(from, to, |u| {
            let take = pick(u);
            if take {
                changes.push(Change::Modified(u.op));
            }
            take
        });
    }

    /// The uses of each result of `op` use the value of `with` at its place instead
    ///
    /// # Panics
    ///
    /// If `with` is not one value per result
    pub fn replace_op_uses(&mut self, op: OpId, with: &[ValueId]) {
        let results: Vec<ValueId> = self.ssa.results(op).to_vec();
        assert_eq!(results.len(), with.len(), "an op replaced by {} values for {} results", with.len(), results.len());
        for (r, w) in results.into_iter().zip(with) {
            self.replace_all_uses(r, *w);
        }
    }

    /// Replaces the results of `op` by `with` and erases it
    pub fn replace_op(&mut self, op: OpId, with: &[ValueId]) {
        self.replace_op_uses(op, with);
        self.erase_op(op);
    }

    /// Makes `with` before `op` (with `new`), takes its results for those of `op`, erases `op`
    pub fn replace_with<T>(&mut self, op: OpId, with: T, new: OperationState<'a>) -> OpId
    where
        O: Contains<T>,
    {
        let saved = self.at.replace(At::Before(op));
        let id = self.create(with, new);
        self.at = saved;
        let results: Vec<ValueId> = self.ssa.results(id).to_vec();
        self.replace_op(op, &results);
        id
    }

    // ---- erasing and moving ----

    /// Erases `op` and everything in it
    ///
    /// # Panics
    ///
    /// If a result of `op` still has a use outside it
    pub fn erase_op(&mut self, op: OpId) {
        let inside: Vec<OpId> = self.ssa.preorder(op).collect();
        self.changes.extend(inside.iter().rev().map(|o| Change::Erased(*o)));
        self.drop_operand_users(&inside);
        self.ssa.erase(op);
    }

    /// Erases `block` and the ops in it
    pub fn erase_block(&mut self, block: BlockId) {
        let ops: Vec<OpId> = self.ssa.block_ops(block).collect();
        for &o in &ops {
            let inside: Vec<OpId> = self.ssa.preorder(o).collect();
            self.changes.extend(inside.iter().rev().map(|x| Change::Erased(*x)));
            self.drop_operand_users(&inside);
        }
        self.ssa.erase_block(block);
    }

    /// The ops that defined an operand of an op about to go may become dead: they are touched
    fn drop_operand_users(&mut self, gone: &[OpId]) {
        for &o in gone {
            for &v in self.ssa.operands(o) {
                if let Some(d) = self.ssa.defining_op(v)
                    && !gone.contains(&d)
                {
                    self.changes.push(Change::Modified(d));
                }
            }
        }
    }

    /// Moves `op` to `at`
    pub fn move_op(&mut self, op: OpId, at: At) {
        self.ssa.move_op(op, at);
        self.changes.push(Change::Inserted(op));
    }

    /// Moves the ops of `source` to `at`, its arguments replaced by `args`, and erases it
    ///
    /// # Panics
    ///
    /// If `args` is not one value per argument of `source`
    pub fn inline_block(&mut self, source: BlockId, at: At, args: &[ValueId]) {
        let params: Vec<ValueId> = self.ssa.args(source).to_vec();
        assert_eq!(params.len(), args.len(), "a block of {} arguments inlined with {} values", params.len(), args.len());
        for (p, a) in params.into_iter().zip(args) {
            self.replace_all_uses(p, *a);
        }
        let moved: Vec<OpId> = self.ssa.block_ops(source).collect();
        self.ssa.splice(source, at);
        self.changes.extend(moved.into_iter().map(Change::Inserted));
        self.ssa.erase_block(source);
    }

    /// Moves the ops of `source` to the end of `dest`, its arguments replaced by `args`
    pub fn merge_blocks(&mut self, source: BlockId, dest: BlockId, args: &[ValueId]) {
        self.inline_block(source, At::End(dest), args);
    }

    /// Moves the blocks of `from` into `to`, the first at `index`
    pub fn inline_region(&mut self, from: RegionId, to: RegionId, index: usize) {
        let moved: Vec<OpId> = self.ssa.blocks(from).iter().flat_map(|b| self.ssa.block_ops(*b)).collect();
        self.ssa.splice_region(from, to, index);
        self.changes.extend(moved.into_iter().map(Change::Inserted));
    }

    /// Erases the blocks control cannot reach from the entry of each region in `regions` and in
    /// the regions nested in what stays (upstream `eraseUnreachableBlocks`); whether it erased any
    pub fn erase_unreachable_blocks(&mut self, regions: &[RegionId]) -> bool {
        let mut erased = false;
        let mut work: Vec<RegionId> = regions.to_vec();
        while let Some(r) = work.pop() {
            let blocks = self.ssa.blocks(r).to_vec();
            let Some(&entry) = blocks.first() else { continue };
            let reachable = reachable_from(self.ssa, entry);
            let dead: Vec<BlockId> = blocks.iter().copied().filter(|b| !reachable.contains(b)).collect();
            if !dead.is_empty() {
                self.erase_blocks(&dead);
                erased = true;
            }
            for b in blocks.into_iter().filter(|b| reachable.contains(b)) {
                for o in self.ssa.block_ops(b) {
                    work.extend_from_slice(self.ssa.regions(o));
                }
            }
        }
        erased
    }

    /// Erases `blocks`, which may use each other's values and branch to each other but are used
    /// by nothing else: their terminators first (no successor left), then each block once nothing
    /// outside it uses its values (what remains is acyclic: a value is used only where its
    /// definition dominates)
    fn erase_blocks(&mut self, blocks: &[BlockId]) {
        for &b in blocks {
            if let Some(t) = self.ssa.last_op(b)
                && !self.ssa.successors(t).is_empty()
                && self.ssa.results(t).iter().all(|v| !self.ssa.has_uses(*v))
            {
                self.erase_op(t);
            }
        }
        let mut left: Vec<BlockId> = blocks.to_vec();
        while !left.is_empty() {
            let at = left.iter().position(|&b| !used_outside(self.ssa, b)).expect("unreachable blocks whose values are used in a cycle");
            let b = left.remove(at);
            self.erase_block(b);
        }
    }

    /// Splits the block of `op` before it: `op` and what follows go to a new block right after
    pub fn split_block(&mut self, op: OpId) -> BlockId {
        self.ssa.split_block(op)
    }
}

/// A rewrite: on op `op` it changes the IR through the rewriter and says whether it did. A function
/// pointer, not a trait object.
pub type Apply<'a, O> = for<'r> fn(&mut Rewriter<'r, 'a, O>, OpId) -> bool;

/// A rewrite pattern: what it applies to, how much it gains, and the rewrite
pub struct Pattern<'a, O> {
    name: &'static str,
    /// Whether the op is one the pattern is for (`None`: any op)
    root: Option<fn(&O) -> bool>,
    benefit: u16,
    apply: Apply<'a, O>,
}

impl<'a, O> Clone for Pattern<'a, O> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'a, O> Copy for Pattern<'a, O> {}

impl<'a, O> core::fmt::Debug for Pattern<'a, O> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Pattern").field("name", &self.name).field("benefit", &self.benefit).finish_non_exhaustive()
    }
}

fn holds<T, O: Contains<T>>(op: &O) -> bool {
    op.as_op().is_some()
}

impl<'a, O: Registry> Pattern<'a, O> {
    /// A pattern for the ops `T`
    pub fn on<T>(name: &'static str, apply: Apply<'a, O>) -> Self
    where
        O: Contains<T>,
    {
        Self { name, root: Some(holds::<T, O>), benefit: 1, apply }
    }

    /// A pattern for any op
    pub fn any(name: &'static str, apply: Apply<'a, O>) -> Self {
        Self { name, root: None, benefit: 1, apply }
    }

    /// With benefit `b`: among the patterns for an op, those of more benefit are tried first
    pub fn benefit(mut self, b: u16) -> Self {
        self.benefit = b;
        self
    }

    #[inline]
    pub fn name(&self) -> &'static str {
        self.name
    }

    #[inline]
    fn matches(&self, op: &O) -> bool {
        self.root.is_none_or(|r| r(op))
    }
}

/// A set of patterns, kept by benefit (more first; equal ones in the order they were added)
#[derive(Debug, Clone)]
pub struct PatternSet<'a, O> {
    patterns: Vec<Pattern<'a, O>>,
}

impl<'a, O> Default for PatternSet<'a, O> {
    fn default() -> Self {
        Self { patterns: Vec::new() }
    }
}

impl<'a, O: Registry> PatternSet<'a, O> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, p: Pattern<'a, O>) -> &mut Self {
        let at = self.patterns.iter().position(|q| q.benefit < p.benefit).unwrap_or(self.patterns.len());
        self.patterns.insert(at, p);
        self
    }

    pub fn extend(&mut self, other: PatternSet<'a, O>) -> &mut Self {
        for p in other.patterns {
            self.add(p);
        }
        self
    }

    /// Keeps the patterns `keep` takes (by name: upstream's `disable-patterns` / `enable-patterns`)
    pub fn retain(&mut self, mut keep: impl FnMut(&Pattern<'a, O>) -> bool) {
        self.patterns.retain(|p| keep(p));
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.patterns.is_empty()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.patterns.len()
    }

    /// Tries the patterns for `op` by benefit until one applies; whether one did
    fn apply_one(&self, r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        for p in &self.patterns {
            if p.matches(r.ssa.op(op)) && (p.apply)(r, op) {
                return true;
            }
        }
        false
    }
}

/// How the greedy driver runs (upstream `GreedyRewriteConfig`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GreedyConfig {
    /// Visits ops before what is in them (upstream `useTopDownTraversal`, true)
    pub top_down: bool,
    /// How many times the worklist is filled anew at most (upstream `maxIterations`, 10)
    pub max_iterations: u32,
    /// How many rewrites at most (upstream `maxNumRewrites`, no limit)
    pub max_rewrites: Option<u64>,
    /// Erases ops that are trivially dead (upstream always does)
    pub erase_dead: bool,
}

impl Default for GreedyConfig {
    fn default() -> Self {
        Self { top_down: true, max_iterations: 10, max_rewrites: None, erase_dead: true }
    }
}

/// What the greedy driver ran into: it stopped before nothing more applied
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the greedy rewrite did not converge after {iterations} iterations")]
pub struct NotConverged {
    pub iterations: u32,
}

/// The ops to visit: each once at a time, in order
struct Worklist {
    list: Vec<OpId>,
    /// The ops in `list` (no duplicates)
    on: alloc::collections::BTreeSet<OpId>,
}

impl Worklist {
    fn new() -> Self {
        Self { list: Vec::new(), on: alloc::collections::BTreeSet::new() }
    }

    fn push(&mut self, op: OpId) {
        if self.on.insert(op) {
            self.list.push(op);
        }
    }

    fn pop(&mut self) -> Option<OpId> {
        let op = self.list.pop()?;
        self.on.remove(&op);
        Some(op)
    }
}

/// Applies `patterns` to the ops inside `root` (not `root` itself) until none applies, as
/// upstream's `applyPatternsGreedily` on its regions. Whether anything changed.
pub fn apply_greedily<'a, O: Registry>(ssa: &mut SSA<'a, O>, root: OpId, patterns: &PatternSet<'a, O>, config: &GreedyConfig) -> Result<bool, NotConverged> {
    let mut changed = false;
    let mut rewrites = 0u64;
    for iteration in 0..config.max_iterations.max(1) {
        let mut inside: Vec<OpId> = ssa.preorder(root).skip(1).collect();
        if !config.top_down {
            inside = ssa.postorder(root);
            inside.pop();
        }
        let mut work = Worklist::new();
        // popped from the end: pushed in reverse so the first op is visited first
        for &op in inside.iter().rev() {
            work.push(op);
        }
        let mut changed_now = false;
        let mut r = Rewriter::new(ssa);
        while let Some(op) = work.pop() {
            if !r.ssa.contains(op) {
                continue;
            }
            if config.erase_dead && is_trivially_dead(r.ssa, op) {
                r.erase_op(op);
            } else {
                r.set_before(op);
                if !patterns.apply_one(&mut r, op) {
                    continue;
                }
                rewrites += 1;
            }
            changed_now = true;
            for c in r.take_changes() {
                match c {
                    // the root is not among the ops the driver visits (upstream: only what is in its regions)
                    Change::Inserted(o) | Change::Modified(o) if o != root && r.ssa.contains(o) => {
                        work.push(o);
                        // its users may match now
                        for &v in r.ssa.results(o) {
                            for u in r.ssa.uses(v) {
                                if u.op != root {
                                    work.push(u.op);
                                }
                            }
                        }
                        if let Some(p) = r.ssa.parent_op(o)
                            && p != root
                        {
                            work.push(p);
                        }
                    }
                    _ => {}
                }
            }
            if config.max_rewrites.is_some_and(|m| rewrites >= m) {
                return Ok(true);
            }
        }
        changed |= changed_now;
        if !changed_now {
            return Ok(changed);
        }
        if iteration + 1 == config.max_iterations.max(1) {
            return Err(NotConverged { iterations: config.max_iterations });
        }
    }
    Ok(changed)
}

/// Applies `patterns` once to each op inside `root`, walking it after what is in it (upstream
/// `walkAndApplyPatterns`): no worklist, no repetition. Whether anything changed.
pub fn walk_and_apply<'a, O: Registry>(ssa: &mut SSA<'a, O>, root: OpId, patterns: &PatternSet<'a, O>) -> bool {
    let mut ops = ssa.postorder(root);
    ops.pop();
    let mut r = Rewriter::new(ssa);
    let mut changed = false;
    for op in ops {
        if !r.ssa.contains(op) {
            continue;
        }
        r.set_before(op);
        changed |= patterns.apply_one(&mut r, op);
    }
    changed
}

/// The blocks control reaches from `entry` through the successors of terminators
fn reachable_from<O: Registry>(ssa: &SSA<'_, O>, entry: BlockId) -> alloc::collections::BTreeSet<BlockId> {
    let mut seen = alloc::collections::BTreeSet::new();
    let mut stack = alloc::vec![entry];
    while let Some(b) = stack.pop() {
        if !seen.insert(b) {
            continue;
        }
        if let Some(t) = ssa.last_op(b) {
            stack.extend(ssa.successors(t).iter().copied().filter(|s| !seen.contains(s)));
        }
    }
    seen
}

/// Whether a value of block `b` (an argument, or a result of an op in it, at any depth) is used
/// outside it, or `b` is a successor of an op outside it
fn used_outside<O: Registry>(ssa: &SSA<'_, O>, b: BlockId) -> bool {
    let inside = |op: OpId| {
        let mut at = ssa.parent_block(op);
        while let Some(x) = at {
            if x == b {
                return true;
            }
            at = ssa.block_parent_op(x).and_then(|p| ssa.parent_block(p));
        }
        false
    };
    if ssa.preds(b).iter().any(|u| !inside(u.op)) {
        return true;
    }
    if ssa.args(b).iter().any(|v| ssa.uses(*v).iter().any(|u| !inside(u.op))) {
        return true;
    }
    ssa.block_ops(b).flat_map(|o| ssa.preorder(o)).any(|o| ssa.results(o).iter().any(|v| ssa.uses(*v).iter().any(|u| !inside(u.op))))
}
