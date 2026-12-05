//! Pattern rewriting: the rewriter every change of a pass goes through, patterns, and the drivers
//! that apply them (upstream `PatternMatch`, `GreedyPatternRewriteDriver`, `walkAndApplyPatterns`).
//!
//! `SSA` itself takes no callback: what a change touched is recorded here, by the rewriter, and
//! the drivers read it back ([`Rewriter::take_changes`]).

use alloc::vec::Vec;
use mlircontext::{At, Attribute, BlockId, Contains, Mapping, OpId, OperationState, RegionId, Registry, Str, Type, ValueId, SSA};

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
    /// The location the ops it makes get, when they have none
    loc: Option<Str<'a>>,
    changes: Vec<Change>,
}

impl<'r, 'a, O: Registry> Rewriter<'r, 'a, O> {
    pub fn new(ssa: &'r mut SSA<'a, O>) -> Self {
        Self { ssa, at: None, loc: None, changes: Vec::new() }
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
        if self.ssa.loc(op).is_none()
            && let Some(l) = &self.loc
        {
            self.ssa.set_loc(op, Some(l.clone()));
        }
        self.ssa.insert(op, at);
        // the next op goes after this one: `After` and `Start` would otherwise reverse the order
        if matches!(at, At::After(_) | At::Start(_)) {
            self.at = Some(At::After(op));
        }
        self.changes.push(Change::Inserted(op));
        op
    }

    /// The ops made from now on get location `loc` (those made with one keep theirs)
    pub fn set_new_loc(&mut self, loc: Option<Str<'a>>) {
        self.loc = loc;
    }

    /// The ops made from now on get the fused location of `ops` (upstream `rewriter.getFusedLoc`)
    pub fn fuse_locs(&mut self, ops: &[OpId]) {
        let owned: Vec<Option<Str<'a>>> = ops.iter().map(|o| self.ssa.loc(*o).cloned()).collect();
        let locs: Vec<Option<&str>> = owned.iter().map(|l| l.as_deref()).collect();
        self.loc = Some(Str::from(fused_loc(&locs)));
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

    /// Adds an argument of type `ty` at the end of `block`
    pub fn add_arg(&mut self, block: BlockId, ty: Type<'a>, loc: Option<Str<'a>>) -> ValueId {
        self.ssa.add_arg(block, ty, loc)
    }

    /// Takes away argument `i` of `block`, used no more
    pub fn erase_arg(&mut self, block: BlockId, i: usize) {
        self.ssa.erase_arg(block, i);
    }

    /// Adds `v` at the end of `op`'s last operand group (upstream `insertOperands` at the end)
    pub fn append_operand(&mut self, op: OpId, v: ValueId) {
        let groups = self.ssa.group_sizes(op, mlircontext::Part::Operands).len();
        let Some(g) = groups.checked_sub(1) else { return };
        let mut vs = self.ssa.operand_group(op, g).to_vec();
        vs.push(v);
        self.modify(op, |ssa| ssa.set_operand_group(op, g, &vs));
    }

    /// `op` made again with the result `extra` after its own (at the end of its last result
    /// group), its regions moved into the new op, its results' uses taken over; the new op
    /// (upstream `memoryslot::replaceWithNewResults`)
    pub fn replace_with_new_results(&mut self, op: OpId, extra: Type<'a>) -> OpId {
        let s = &*self.ssa;
        let groups = |part| s.group_sizes(op, part).to_vec();
        let mut new = OperationState { attrs: s.attrs(op).to_vec(), loc: s.loc(op).cloned(), ..OperationState::default() };
        for g in 0..groups(mlircontext::Part::Operands).len() {
            new.operands.push(s.operand_group(op, g).to_vec());
        }
        for g in 0..groups(mlircontext::Part::Results).len() {
            new.results.push(s.result_group(op, g).iter().map(|v| s.value_type(*v).clone()).collect());
        }
        match new.results.last_mut() {
            Some(last) => last.push(extra),
            None => new.results.push(alloc::vec![extra]),
        }
        for g in 0..groups(mlircontext::Part::Successors).len() {
            new.successors.push(s.successor_group(op, g).to_vec());
        }
        new.regions = groups(mlircontext::Part::Regions);
        let (o, old_results, old_regions) = (s.op(op).clone(), s.results(op).to_vec(), s.regions(op).to_vec());
        self.set_before(op);
        let made = self.create_op(o, new);
        let new_regions = self.ssa.regions(made).to_vec();
        for (from, to) in old_regions.into_iter().zip(new_regions) {
            self.inline_region(from, to, 0);
        }
        let new_results: Vec<ValueId> = self.ssa.results(made)[..old_results.len()].to_vec();
        for (from, to) in old_results.into_iter().zip(new_results) {
            self.replace_all_uses(from, to);
        }
        self.erase_op(op);
        made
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

/// A rewrite pattern: a type, its name, how much it gains, which ops it is for and the rewrite
/// (upstream `RewritePattern`). No function pointer: a set of patterns is a type as well.
pub trait Pattern<'a, O> {
    const NAME: &'static str;
    /// Among the patterns for an op, those of more benefit are tried first
    const BENEFIT: u16 = 1;

    /// Whether the pattern is for `op` (a pattern for the ops `T` says
    /// `Contains::<T>::as_op(op).is_some()`; the default: any op)
    #[inline]
    fn matches(op: &O) -> bool {
        let _ = op;
        true
    }

    /// Changes the IR through the rewriter at `op`; whether it did
    fn apply(r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool;
}

/// A set of patterns: `()`, a pattern and the rest `(P, Rest)`, or two sets `BothPatterns<A, B>`. Its
/// patterns are numbered `0..LEN` in the order the type lists them, but that order is not the
/// order they are tried in: a [`Selection`] orders them by benefit, then by name.
pub trait Patterns<'a, O> {
    const LEN: usize;

    fn name(i: usize) -> &'static str;

    fn benefit(i: usize) -> u16;

    fn matches(i: usize, op: &O) -> bool;

    fn apply(i: usize, r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool;
}

impl<'a, O> Patterns<'a, O> for () {
    const LEN: usize = 0;

    fn name(_: usize) -> &'static str {
        unreachable!("no pattern in ()")
    }

    fn benefit(_: usize) -> u16 {
        unreachable!("no pattern in ()")
    }

    fn matches(_: usize, _: &O) -> bool {
        false
    }

    fn apply(_: usize, _: &mut Rewriter<'_, 'a, O>, _: OpId) -> bool {
        false
    }
}

impl<'a, O, P: Pattern<'a, O>, Rest: Patterns<'a, O>> Patterns<'a, O> for (P, Rest) {
    const LEN: usize = 1 + Rest::LEN;

    #[inline]
    fn name(i: usize) -> &'static str {
        if i == 0 { P::NAME } else { Rest::name(i - 1) }
    }

    #[inline]
    fn benefit(i: usize) -> u16 {
        if i == 0 { P::BENEFIT } else { Rest::benefit(i - 1) }
    }

    #[inline]
    fn matches(i: usize, op: &O) -> bool {
        if i == 0 { P::matches(op) } else { Rest::matches(i - 1, op) }
    }

    #[inline]
    fn apply(i: usize, r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        if i == 0 { P::apply(r, op) } else { Rest::apply(i - 1, r, op) }
    }
}

/// Two sets of patterns as one
pub struct BothPatterns<A, B>(core::marker::PhantomData<(A, B)>);

impl<'a, O, A: Patterns<'a, O>, B: Patterns<'a, O>> Patterns<'a, O> for BothPatterns<A, B> {
    const LEN: usize = A::LEN + B::LEN;

    #[inline]
    fn name(i: usize) -> &'static str {
        if i < A::LEN { A::name(i) } else { B::name(i - A::LEN) }
    }

    #[inline]
    fn benefit(i: usize) -> u16 {
        if i < A::LEN { A::benefit(i) } else { B::benefit(i - A::LEN) }
    }

    #[inline]
    fn matches(i: usize, op: &O) -> bool {
        if i < A::LEN { A::matches(i, op) } else { B::matches(i - A::LEN, op) }
    }

    #[inline]
    fn apply(i: usize, r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        if i < A::LEN { A::apply(i, r, op) } else { B::apply(i - A::LEN, r, op) }
    }
}

/// The patterns of set `P` a driver tries, in the order it tries them: by benefit (more first),
/// then by name, so the order the set lists them in changes nothing
pub struct Selection<'a, O, P> {
    order: Vec<usize>,
    _set: core::marker::PhantomData<fn() -> (&'a (), O, P)>,
}

impl<'a, O, P> core::fmt::Debug for Selection<'a, O, P> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Selection").field("order", &self.order).finish()
    }
}

impl<'a, O: Registry, P: Patterns<'a, O>> Selection<'a, O, P> {
    /// Every pattern of the set
    pub fn all() -> Self {
        Self::filtered(|_| true)
    }

    /// The patterns whose name `keep` takes (upstream's `disable-patterns` / `enable-patterns`)
    pub fn filtered(mut keep: impl FnMut(&str) -> bool) -> Self {
        let mut order: Vec<usize> = (0..P::LEN).filter(|i| keep(P::name(*i))).collect();
        order.sort_by(|a, b| P::benefit(*b).cmp(&P::benefit(*a)).then_with(|| P::name(*a).cmp(P::name(*b))));
        Self { order, _set: core::marker::PhantomData }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.order.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// The names, in the order the patterns are tried
    pub fn names(&self) -> Vec<&'static str> {
        self.order.iter().map(|i| P::name(*i)).collect()
    }

    /// Tries the patterns for `op` in order until one applies; whether one did
    pub(crate) fn apply_one(&self, r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        for &i in &self.order {
            if P::matches(i, r.ssa.op(op)) && P::apply(i, r, op) {
                return true;
            }
        }
        false
    }
}

// ---- folding, canonicalization, constants: static, by type lists ----
//
// mlirpass defines these traits and implements them for the ops of mlirformat (a trait of this
// crate on a type of another: the orphan rule allows it). An op folds (`Fold`) and has
// canonicalization patterns (`Canonicalize`); a dialect says which of its ops do and how it makes
// constants (`DialectRewrites`, type lists of ops); a registry says its dialects (`Rewrites`, a
// type list of dialects: mlirformat's `Registry::Dialects`). Every step is a type: no function
// pointer, no macro, no dynamic dispatch.

/// One result of a fold: a value already there, or a constant to make
#[derive(Debug, Clone, PartialEq)]
pub enum Folded<'a> {
    Value(ValueId),
    Attr(Attribute<'a>),
}

/// What a fold gives: one per result of the op
pub type Folds<'a> = Vec<Folded<'a>>;

/// The constant value of each operand of an op, where it has one (upstream's fold adaptor)
pub type Operands<'o, 'a> = &'o [Option<Attribute<'a>>];

/// What a fold did (upstream `OpFoldResult` / `LogicalResult` of `fold`)
#[derive(Debug, Clone, PartialEq)]
pub enum FoldResult<'a> {
    /// It does not fold
    Failed,
    /// It changed the op in place (its operands, its properties): the op stays
    InPlace,
    /// The op's results, one per result: the op goes
    Results(Folds<'a>),
}

impl<'a> From<Folded<'a>> for FoldResult<'a> {
    fn from(f: Folded<'a>) -> Self {
        FoldResult::Results(alloc::vec![f])
    }
}

impl<'a> From<Option<Folded<'a>>> for FoldResult<'a> {
    fn from(f: Option<Folded<'a>>) -> Self {
        f.map_or(FoldResult::Failed, FoldResult::from)
    }
}

impl From<ValueId> for Folded<'_> {
    fn from(v: ValueId) -> Self {
        Folded::Value(v)
    }
}

impl<'a> From<Attribute<'a>> for Folded<'a> {
    fn from(a: Attribute<'a>) -> Self {
        Folded::Attr(a)
    }
}

/// An op that folds (upstream `hasFolder`), in registry `O` (a fold that looks at the ops
/// defining its operands asks `O` for them: `O: Contains<NegF>`): from op `op` (a `Self`) and the
/// constant values of its operands, its results without it, or the op changed in place. A
/// constant-like op folds to its value: that is how the values of the operands of others are
/// known.
pub trait Fold<'a, O> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, operands: Operands<'_, 'a>) -> FoldResult<'a>;
}

/// An op with canonicalization patterns (upstream `hasCanonicalizer`), for registry `O`
pub trait Canonicalize<'a, O> {
    type Patterns: Patterns<'a, O>;
}

/// How a dialect makes a constant op of value `value` and type `ty` at the rewriter's insertion
/// point (upstream `Dialect::materializeConstant`); `None`: it cannot
pub trait Materialize<'a, O> {
    fn materialize(r: &mut Rewriter<'_, 'a, O>, value: &Attribute<'a>, ty: &Type<'a>) -> Option<ValueId>;
}

/// The constants of a dialect that makes none
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoConstants;

impl<'a, O> Materialize<'a, O> for NoConstants {
    #[inline]
    fn materialize(_: &mut Rewriter<'_, 'a, O>, _: &Attribute<'a>, _: &Type<'a>) -> Option<ValueId> {
        None
    }
}

/// A type list of ops that fold: `()`, `(T, Rest)`
pub trait FoldList<'a, O> {
    /// The fold of `op` if it is one of the list (`None`: it is not)
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, operands: Operands<'_, 'a>) -> Option<FoldResult<'a>>;
}

impl<'a, O> FoldList<'a, O> for () {
    #[inline]
    fn fold(_: &mut SSA<'a, O>, _: OpId, _: Operands<'_, 'a>) -> Option<FoldResult<'a>> {
        None
    }
}

impl<'a, O: Registry + Contains<T>, T: Fold<'a, O>, Rest: FoldList<'a, O>> FoldList<'a, O> for (T, Rest) {
    #[inline]
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, operands: Operands<'_, 'a>) -> Option<FoldResult<'a>> {
        if ssa.is::<T>(op) { Some(T::fold(ssa, op, operands)) } else { Rest::fold(ssa, op, operands) }
    }
}

/// mlirpass's side of a dialect, for registry `O`: its ops that fold, the canonicalization
/// patterns of its ops, and how it makes constants. Written once per dialect, in the dialect's
/// `mod.rs` of mlirpass.
pub trait DialectRewrites<'a, O> {
    type Folds: FoldList<'a, O>;
    type Canonicalizations: Patterns<'a, O>;
    type Constants: Materialize<'a, O>;

    // ---- the inliner's questions of the dialect (upstream `DialectInlinerInterface`; by
    // default the dialect has none: nothing of it is inlined) ----

    /// `isLegalToInline(call, callable, wouldBeCloned)`: whether call `call` of the dialect may
    /// have `callable` inlined
    fn is_legal_to_inline_call(ssa: &SSA<'a, O>, call: OpId, callable: OpId, would_be_cloned: bool) -> bool {
        let _ = (ssa, call, callable, would_be_cloned);
        false
    }

    /// `isLegalToInline(dest, src, wouldBeCloned)`: whether region `src` may be inlined into
    /// `dest`, a region of an op of the dialect
    fn is_legal_to_inline_region(ssa: &SSA<'a, O>, dest: RegionId, src: RegionId, would_be_cloned: bool) -> bool {
        let _ = (ssa, dest, src, would_be_cloned);
        false
    }

    /// `isLegalToInline(op, dest, wouldBeCloned)`: whether `op`, of the dialect, may be inlined
    /// into region `dest`
    fn is_legal_to_inline_op(ssa: &SSA<'a, O>, op: OpId, dest: RegionId, would_be_cloned: bool) -> bool {
        let _ = (ssa, op, dest, would_be_cloned);
        false
    }

    /// `shouldAnalyzeRecursively`: whether the ops in the regions of `op` are asked too
    fn should_analyze_recursively(ssa: &SSA<'a, O>, op: OpId) -> bool {
        let _ = (ssa, op);
        true
    }

    /// `handleTerminator(op, newDest)`: terminator `op` of an inlined region of several blocks
    /// made to branch to `new_dest`
    fn handle_terminator_block(rw: &mut Rewriter<'_, 'a, O>, op: OpId, new_dest: BlockId) {
        let _ = (rw, op, new_dest);
    }

    /// `handleTerminator(op, valuesToReplace)`: terminator `op` of an inlined region of one block,
    /// what it returns taking the uses of `values` (the call's results)
    fn handle_terminator_values(rw: &mut Rewriter<'_, 'a, O>, op: OpId, values: &[ValueId]) {
        let _ = (rw, op, values);
    }

    /// `materializeCallConversion`: `input` converted to `ty` where a call of the dialect and
    /// its callable disagree on a type, at the insertion point
    fn materialize_call_conversion(rw: &mut Rewriter<'_, 'a, O>, input: ValueId, ty: &Type<'a>, loc: Option<Str<'a>>) -> Option<OpId> {
        let _ = (rw, input, ty, loc);
        None
    }

    /// `handleArgument`: argument `value` of callable `callable` of the dialect as `call` passes
    /// it (its argument attributes `attrs`), at the insertion point
    fn handle_argument(rw: &mut Rewriter<'_, 'a, O>, call: OpId, callable: OpId, value: ValueId, attrs: Option<&Attribute<'a>>) -> ValueId {
        let _ = (rw, call, callable, attrs);
        value
    }

    /// `handleResult`: result `value` of callable `callable` of the dialect as `call` returns it
    /// (its result attributes `attrs`), at the insertion point
    fn handle_result(rw: &mut Rewriter<'_, 'a, O>, call: OpId, callable: OpId, value: ValueId, attrs: Option<&Attribute<'a>>) -> ValueId {
        let _ = (rw, call, callable, attrs);
        value
    }

    /// `processInlinedCallBlocks`: what call `call` of the dialect does to `blocks`, the blocks
    /// inlined for it
    fn process_inlined_call_blocks(rw: &mut Rewriter<'_, 'a, O>, call: OpId, blocks: &[BlockId]) {
        let _ = (rw, call, blocks);
    }

    /// `allowSingleBlockOptimization`: whether `blocks`, inlined into `dest` (a region of an op
    /// of the dialect), are merged with the call's block when there is one
    fn allow_single_block_optimization(ssa: &SSA<'a, O>, dest: RegionId, blocks: &[BlockId]) -> bool {
        let _ = (ssa, dest, blocks);
        true
    }
}

/// Which of the dialect hooks the inliner asks, and of whom: [`DialectList::inliner`] answers
/// it by the dialect of the op it names
pub enum InlinerAsk<'q, 'a> {
    LegalCall { call: OpId, callable: OpId, would_be_cloned: bool },
    LegalRegion { dest: RegionId, src: RegionId, would_be_cloned: bool },
    LegalOp { op: OpId, dest: RegionId, would_be_cloned: bool },
    AnalyzeRecursively { op: OpId },
    TerminatorBlock { op: OpId, new_dest: BlockId },
    TerminatorValues { op: OpId, values: &'q [ValueId] },
    CallConversion { call: OpId, input: ValueId, ty: &'q Type<'a>, loc: Option<Str<'a>> },
    Argument { call: OpId, callable: OpId, value: ValueId, attrs: Option<&'q Attribute<'a>> },
    Result { call: OpId, callable: OpId, value: ValueId, attrs: Option<&'q Attribute<'a>> },
    InlinedBlocks { call: OpId, blocks: &'q [BlockId] },
    SingleBlock { dest: RegionId, blocks: &'q [BlockId] },
}

impl InlinerAsk<'_, '_> {
    /// The op whose dialect answers: the call, the op of the destination region, the op, the
    /// terminator or the callable
    fn of<O: Registry>(&self, ssa: &SSA<'_, O>) -> Option<OpId> {
        match *self {
            InlinerAsk::LegalCall { call, .. } | InlinerAsk::CallConversion { call, .. } | InlinerAsk::InlinedBlocks { call, .. } => Some(call),
            InlinerAsk::LegalRegion { dest, .. } | InlinerAsk::SingleBlock { dest, .. } => ssa.region_parent(dest),
            InlinerAsk::LegalOp { op, .. } | InlinerAsk::AnalyzeRecursively { op } | InlinerAsk::TerminatorBlock { op, .. } | InlinerAsk::TerminatorValues { op, .. } => Some(op),
            InlinerAsk::Argument { callable, .. } | InlinerAsk::Result { callable, .. } => Some(callable),
        }
    }
}

/// What the dialect answered to an [`InlinerAsk`]: whether (`Legal*`, `AnalyzeRecursively`),
/// a value (`Argument`, `Result`), an op (`CallConversion`: none where it made none), nothing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlinerAnswer {
    Bool(bool),
    Value(ValueId),
    Op(Option<OpId>),
    Done,
}

/// `ask` of dialect `D`
fn ask_dialect<'a, O: Registry, D: DialectRewrites<'a, O>>(rw: &mut Rewriter<'_, 'a, O>, ask: InlinerAsk<'_, 'a>) -> InlinerAnswer {
    match ask {
        InlinerAsk::LegalCall { call, callable, would_be_cloned } => InlinerAnswer::Bool(D::is_legal_to_inline_call(rw.ssa, call, callable, would_be_cloned)),
        InlinerAsk::LegalRegion { dest, src, would_be_cloned } => InlinerAnswer::Bool(D::is_legal_to_inline_region(rw.ssa, dest, src, would_be_cloned)),
        InlinerAsk::LegalOp { op, dest, would_be_cloned } => InlinerAnswer::Bool(D::is_legal_to_inline_op(rw.ssa, op, dest, would_be_cloned)),
        InlinerAsk::AnalyzeRecursively { op } => InlinerAnswer::Bool(D::should_analyze_recursively(rw.ssa, op)),
        InlinerAsk::SingleBlock { dest, blocks } => InlinerAnswer::Bool(D::allow_single_block_optimization(rw.ssa, dest, blocks)),
        InlinerAsk::TerminatorBlock { op, new_dest } => {
            D::handle_terminator_block(rw, op, new_dest);
            InlinerAnswer::Done
        }
        InlinerAsk::TerminatorValues { op, values } => {
            D::handle_terminator_values(rw, op, values);
            InlinerAnswer::Done
        }
        InlinerAsk::CallConversion { input, ty, loc, .. } => InlinerAnswer::Op(D::materialize_call_conversion(rw, input, ty, loc)),
        InlinerAsk::Argument { call, callable, value, attrs } => InlinerAnswer::Value(D::handle_argument(rw, call, callable, value, attrs)),
        InlinerAsk::Result { call, callable, value, attrs } => InlinerAnswer::Value(D::handle_result(rw, call, callable, value, attrs)),
        InlinerAsk::InlinedBlocks { call, blocks } => {
            D::process_inlined_call_blocks(rw, call, blocks);
            InlinerAnswer::Done
        }
    }
}

/// A type list of dialects: `()`, `(D, Rest)`
pub trait DialectList<'a, O> {
    /// The canonicalization patterns of every dialect of the list
    type Patterns: Patterns<'a, O>;

    /// Folds `op` by the dialect of the list that has it, its constants made by that dialect;
    /// whether it folded
    fn try_fold(r: &mut Rewriter<'_, 'a, O>, op: OpId, operands: Operands<'_, 'a>) -> bool;

    /// The value of constant-like `op`, by the dialect that has it (a constant folds to its value
    /// and changes nothing)
    fn constant(ssa: &mut SSA<'a, O>, op: OpId) -> Option<Attribute<'a>>;

    /// `ask` answered by the dialect of the list that has its op; none where none has it
    fn inliner(rw: &mut Rewriter<'_, 'a, O>, ask: InlinerAsk<'_, 'a>) -> Option<InlinerAnswer>;
}

impl<'a, O> DialectList<'a, O> for () {
    type Patterns = ();

    #[inline]
    fn try_fold(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: Operands<'_, 'a>) -> bool {
        false
    }

    #[inline]
    fn constant(_: &mut SSA<'a, O>, _: OpId) -> Option<Attribute<'a>> {
        None
    }

    #[inline]
    fn inliner(_: &mut Rewriter<'_, 'a, O>, _: InlinerAsk<'_, 'a>) -> Option<InlinerAnswer> {
        None
    }
}

impl<'a, O: Registry + mlirformat::Embed<D>, D: DialectRewrites<'a, O>, Rest: DialectList<'a, O>> DialectList<'a, O> for (D, Rest) {
    type Patterns = BothPatterns<D::Canonicalizations, Rest::Patterns>;

    fn try_fold(r: &mut Rewriter<'_, 'a, O>, op: OpId, operands: Operands<'_, 'a>) -> bool {
        match D::Folds::fold(r.ssa, op, operands) {
            Some(FoldResult::Results(folds)) => apply_fold::<O, D::Constants>(r, op, folds),
            Some(FoldResult::InPlace) => {
                r.changes.push(Change::Modified(op));
                true
            }
            Some(FoldResult::Failed) => false,
            None => Rest::try_fold(r, op, operands),
        }
    }

    fn constant(ssa: &mut SSA<'a, O>, op: OpId) -> Option<Attribute<'a>> {
        match D::Folds::fold(ssa, op, &[]) {
            Some(FoldResult::Results(folds)) => match folds.as_slice() {
                [Folded::Attr(a)] => Some(a.clone()),
                _ => None,
            },
            Some(_) => None,
            None => Rest::constant(ssa, op),
        }
    }

    fn inliner(rw: &mut Rewriter<'_, 'a, O>, ask: InlinerAsk<'_, 'a>) -> Option<InlinerAnswer> {
        let op = ask.of(rw.ssa)?;
        if rw.ssa.op(op).as_dialect().is_some() {
            return Some(ask_dialect::<O, D>(rw, ask));
        }
        Rest::inliner(rw, ask)
    }
}

/// What the rewriting passes need of a registry: its dialects, a type list each of whose
/// dialects has its [`DialectRewrites`]. A registry of mlirformat (`#[mlir::registry]`,
/// `#[mlir::dialect]`) has it from its `Registry::Dialects`.
pub trait Rewrites<'a>: mlirformat::Registry<'a> {
    type Dialects: DialectList<'a, Self>;
}

impl<'a, O> Rewrites<'a> for O
where
    O: mlirformat::Registry<'a>,
    <O as mlirformat::Registry<'a>>::Dialects: DialectList<'a, O>,
{
    type Dialects = <O as mlirformat::Registry<'a>>::Dialects;
}

/// The value of a constant-like op (what it folds to), if it is one (upstream `m_Constant`)
pub fn constant_value<'a, O: Rewrites<'a>>(ssa: &mut SSA<'a, O>, op: OpId) -> Option<Attribute<'a>> {
    if !ssa.spec(op).traits.set.constant_like {
        return None;
    }
    <O as Rewrites<'a>>::Dialects::constant(ssa, op)
}

/// The constant value of each operand of `op`, where its definition is constant-like
pub fn operand_constants<'a, O: Rewrites<'a>>(ssa: &mut SSA<'a, O>, op: OpId) -> Vec<Option<Attribute<'a>>> {
    let defs: Vec<Option<OpId>> = ssa.operands(op).iter().map(|v| ssa.defining_op(*v)).collect();
    defs.into_iter().map(|d| d.and_then(|d| constant_value(ssa, d))).collect()
}

/// Folds `op`: its results replaced by the values of its fold, constants made before it by its
/// dialect; whether it folded. A constant stays (it is what others fold to), and an op that folds
/// to its own results is left as is.
pub fn try_fold<'a, O: Rewrites<'a>>(r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    if r.ssa.spec(op).traits.set.constant_like {
        return false;
    }
    let operands = operand_constants(r.ssa, op);
    <O as Rewrites<'a>>::Dialects::try_fold(r, op, &operands)
}

impl<'r, 'a, O: Rewrites<'a> + Contains<mlirformat::builtin::UnrealizedConversionCast<'a>>> Rewriter<'r, 'a, O> {
    /// Makes `op` with `new` at the insertion point and folds it (upstream `createOrFold`): its
    /// first result, else what it folded to
    pub fn put_or_fold<T>(&mut self, op: T, new: OperationState<'a>) -> ValueId
    where
        O: Contains<T>,
    {
        let id = self.create(op, new);
        let v = self.ssa.result(id, 0);
        // a user to read the replacement off
        let ty = self.ssa.value_type(v).clone();
        let saved = self.at.replace(At::After(id));
        let parts = mlirformat::builtin::UnrealizedConversionCastParts { inputs: alloc::vec![v], input_types: alloc::vec![ty.clone()], outputs: alloc::vec![ty] };
        let probe = self.create(mlirformat::builtin::UnrealizedConversionCast::default(), mlirformat::builtin::UnrealizedConversionCast::state(parts, Vec::new(), None));
        self.at = saved;
        try_fold(self, id);
        let folded = self.ssa.operand(probe, 0);
        self.erase_op(probe);
        folded
    }
}

fn apply_fold<'a, O: Registry, M: Materialize<'a, O>>(r: &mut Rewriter<'_, 'a, O>, op: OpId, folds: Folds<'a>) -> bool {
    let results: Vec<ValueId> = r.ssa.results(op).to_vec();
    if folds.len() != results.len() {
        return false;
    }
    // its own results: it changed in place (upstream's fold returning the op's result)
    if folds.iter().zip(&results).all(|(f, v)| *f == Folded::Value(*v)) {
        r.changes.push(Change::Modified(op));
        return true;
    }
    let saved = r.at.replace(At::Before(op));
    let mut with = Vec::with_capacity(folds.len());
    for (f, v) in folds.into_iter().zip(&results) {
        match f {
            Folded::Value(x) => with.push(x),
            Folded::Attr(a) => {
                let ty = r.ssa.value_type(*v).clone();
                match M::materialize(r, &a, &ty) {
                    Some(x) => with.push(x),
                    None => {
                        r.at = saved;
                        return false;
                    }
                }
            }
        }
    }
    r.at = saved;
    r.replace_op(op, &with);
    true
}

/// What the greedy driver folds with: [`Folding`] for a registry with [`Rewrites`], or
/// [`NoFolding`]
pub trait Folder<'a, O> {
    fn try_fold(r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool;

    /// The value of `op` where it is a constant the driver uniques (upstream's `m_Constant` of
    /// `OperationFolder::insertKnownConstant`); none where it folds nothing
    fn constant(ssa: &mut SSA<'a, O>, op: OpId) -> Option<Attribute<'a>>;
}

/// Folds each op by its dialect
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Folding;

impl<'a, O: Rewrites<'a>> Folder<'a, O> for Folding {
    #[inline]
    fn try_fold(r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        try_fold(r, op)
    }

    #[inline]
    fn constant(ssa: &mut SSA<'a, O>, op: OpId) -> Option<Attribute<'a>> {
        constant_value(ssa, op)
    }
}

/// Folds nothing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoFolding;

impl<'a, O> Folder<'a, O> for NoFolding {
    #[inline]
    fn try_fold(_: &mut Rewriter<'_, 'a, O>, _: OpId) -> bool {
        false
    }

    #[inline]
    fn constant(_: &mut SSA<'a, O>, _: OpId) -> Option<Attribute<'a>> {
        None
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

/// The constants the greedy driver uniqued as it filled its worklist (upstream
/// `OperationFolder`, one each fill): by insertion region, each of its dialect, value and type
#[derive(Default)]
struct ConstantFolder<'a> {
    scopes: Vec<(RegionId, Vec<(&'static str, Attribute<'a>, Type<'a>, OpId)>)>,
}

impl<'a> ConstantFolder<'a> {
    /// `insertKnownConstant`: constant `op` of `value` taken as its region's, hoisted to the
    /// front of the region's entry block (where it is not there already or after another of
    /// those taken); false where one of the same was taken before, `op` then replaced by it
    fn insert_known<O: Registry>(&mut self, ssa: &mut SSA<'a, O>, op: OpId, value: Attribute<'a>) -> bool {
        let Some(block) = ssa.parent_block(op) else { return true };
        let Some(&result) = ssa.results(op).first() else { return true };
        let Some(region) = insertion_region(ssa, block) else { return true };
        let dialect = ssa.spec(op).name.split('.').next().unwrap_or("");
        let ty = ssa.value_type(result).clone();
        let scope = match self.scopes.iter().position(|(r, _)| *r == region) {
            Some(i) => i,
            None => {
                self.scopes.push((region, Vec::new()));
                self.scopes.len() - 1
            }
        };
        let found = self.scopes[scope].1.iter().find(|(d, a, t, _)| *d == dialect && *a == value && *t == ty).map(|e| e.3);
        if let Some(existing) = found {
            let with = ssa.result(existing, 0);
            for (old, new) in ssa.results(op).to_vec().into_iter().zip([with]) {
                ssa.replace_all_uses(old, new);
            }
            ssa.erase(op);
            ssa.set_loc(existing, None);
            return false;
        }
        let Some(&entry) = ssa.blocks(region).first() else { return true };
        let owned = ssa.prev_op(op).is_some_and(|p| self.scopes[scope].1.iter().any(|e| e.3 == p));
        if block != entry {
            ssa.move_op(op, At::Start(entry));
            ssa.set_loc(op, None);
        } else if ssa.first_op(entry) != Some(op) && !owned {
            ssa.move_op(op, At::Start(entry));
        }
        self.scopes[scope].1.push((dialect, value, ty, op));
        true
    }
}

/// `getInsertionRegion`: the region a constant of `block` goes to, the nearest of an op isolated
/// from above or at the top
fn insertion_region<O: Registry>(ssa: &SSA<'_, O>, mut block: BlockId) -> Option<RegionId> {
    loop {
        let region = ssa.block_parent(block)?;
        let Some(parent) = ssa.region_parent(region) else { return Some(region) };
        match ssa.parent_block(parent) {
            Some(b) if !ssa.spec(parent).traits.set.is_isolated_from_above => block = b,
            _ => return Some(region),
        }
    }
}

/// Applies `patterns` to the ops inside `root` (not `root` itself) until none applies, each op
/// folded by `F` before its patterns, as upstream's `applyPatternsGreedily` on its regions.
/// Whether anything changed.
pub fn apply_greedily<'a, O: mlirformat::Registry<'a>, P: Patterns<'a, O>, F: Folder<'a, O>>(ssa: &mut SSA<'a, O>, root: OpId, patterns: &Selection<'a, O, P>, config: &GreedyConfig) -> Result<bool, NotConverged> {
    let mut changed = false;
    let mut rewrites = 0u64;
    for iteration in 0..config.max_iterations.max(1) {
        let mut inside: Vec<OpId> = ssa.preorder(root).skip(1).collect();
        if !config.top_down {
            inside = ssa.postorder(root);
            inside.pop();
        }
        // upstream's `OperationFolder` as the worklist is filled: each constant uniqued in its
        // insertion region and hoisted to its front (a duplicate replaced, not visited)
        let mut folder = ConstantFolder::default();
        let mut visit = Vec::with_capacity(inside.len());
        for op in inside {
            if let Some(value) = F::constant(ssa, op)
                && !folder.insert_known(ssa, op, value)
            {
                changed = true;
                continue;
            }
            visit.push(op);
        }
        let mut work = Worklist::new();
        // popped from the end: pushed in reverse so the first op is visited first
        for &op in visit.iter().rev() {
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
                if !F::try_fold(&mut r, op) && !patterns.apply_one(&mut r, op) {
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
pub fn walk_and_apply<'a, O: Registry, P: Patterns<'a, O>>(ssa: &mut SSA<'a, O>, root: OpId, patterns: &Selection<'a, O, P>) -> bool {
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

/// The location fusing `locs` (upstream `FusedLoc::get`): their parts, nested fusions flattened,
/// unknown ones and repeats dropped; one part alone is itself, none is unknown
pub fn fused_loc(locs: &[Option<&str>]) -> alloc::string::String {
    let mut out: Vec<&str> = Vec::new();
    let mut parts: Vec<&str> = Vec::new();
    for l in locs.iter().flatten() {
        let l = l.trim();
        match l.strip_prefix("fused[").and_then(|r| r.strip_suffix(']')) {
            Some(inner) => parts.extend(split_top(inner)),
            None => parts.push(l),
        }
    }
    for p in parts {
        if p != "unknown" && !out.contains(&p) {
            out.push(p);
        }
    }
    match out.as_slice() {
        [] => "unknown".into(),
        [one] => (*one).into(),
        _ => alloc::format!("fused[{}]", out.join(", ")),
    }
}

/// `s` split at its commas outside brackets and quotes
fn split_top(s: &str) -> Vec<&str> {
    let (mut out, mut depth, mut start, mut quoted, mut escaped) = (Vec::new(), 0i32, 0usize, false, false);
    for (i, c) in s.char_indices() {
        if quoted {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => quoted = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => quoted = true,
            '(' | '[' | '<' | '{' => depth += 1,
            ')' | ']' | '>' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(s[start..].trim());
    out
}

// ---- dialect conversion (upstream `DialectConversion`) ----
//
// What a conversion may leave is a type list of ops (`OpSet`), not names; its patterns are the
// `Pattern` types of the greedy driver, tried only at the ops the target does not allow. No type
// converter yet: the conversions ported so far keep their types.

/// One entry of an [`OpSet`]: an op, or every op of a dialect
pub trait OpKind<O> {
    /// Whether `op` is of it
    fn has(op: &O) -> bool;
}

/// The op `T`
pub struct IsOp<T>(core::marker::PhantomData<T>);

impl<O: Contains<T>, T> OpKind<O> for IsOp<T> {
    #[inline]
    fn has(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }
}

/// Every op (with [`Except`], upstream's full conversion: all but the legal ones illegal)
pub struct EveryOp;

impl<O> OpKind<O> for EveryOp {
    #[inline]
    fn has(_: &O) -> bool {
        true
    }
}

/// Every op of dialect `D` (its enum, as mlirformat's registry embeds it)
pub struct InDialect<D>(core::marker::PhantomData<D>);

impl<O: mlirformat::Embed<D>, D> OpKind<O> for InDialect<D> {
    #[inline]
    fn has(op: &O) -> bool {
        mlirformat::Embed::<D>::as_dialect(op).is_some()
    }
}

/// The ops of `K` but those of `Allowed` (upstream an illegal dialect with some of its ops
/// legal: `addIllegalDialect` and then `addLegalOp`)
pub struct Except<K, Allowed>(core::marker::PhantomData<(K, Allowed)>);

impl<O, K: OpKind<O>, Allowed: OpSet<O>> OpKind<O> for Except<K, Allowed> {
    #[inline]
    fn has(op: &O) -> bool {
        K::has(op) && !Allowed::has(op)
    }
}

/// A set of ops as a type list of [`OpKind`]s: `()`, `(K, Rest)`
pub trait OpSet<O> {
    /// Whether `op` is one of the set
    fn has(op: &O) -> bool;
}

impl<O> OpSet<O> for () {
    #[inline]
    fn has(_: &O) -> bool {
        false
    }
}

impl<O, K: OpKind<O>, Rest: OpSet<O>> OpSet<O> for (K, Rest) {
    #[inline]
    fn has(op: &O) -> bool {
        K::has(op) || Rest::has(op)
    }
}

/// What a conversion must make go: the ops of `Illegal` (upstream `ConversionTarget::addIllegalOp`
/// and `addIllegalDialect`, as the ops listed)
pub struct Target<Illegal>(core::marker::PhantomData<Illegal>);

impl<Illegal> Target<Illegal> {
    /// Whether `op` is one the conversion must make go
    #[inline]
    pub fn illegal<O: Registry>(ssa: &SSA<'_, O>, op: OpId) -> bool
    where
        Illegal: OpSet<O>,
    {
        Illegal::has(ssa.op(op))
    }
}

/// Applies `patterns` to the ops inside `root` that `Convert` or `Illegal` lists until none of
/// them changes any more (upstream `applyPartialConversion`): an op of `Illegal` left is an error
/// (`failed to legalize operation`), one only of `Convert` (neither legal nor illegal to the
/// target) may stay, as upstream lets it. Ops the patterns make are tried in turn (an op unrolled
/// into illegal scalar ops converts them too). Unlike upstream, a pattern that fails half way is
/// not rolled back: patterns check before they change anything.
pub fn apply_partial_conversion<'a, O: Registry, P: Patterns<'a, O>, Convert: OpSet<O>, Illegal: OpSet<O>>(ssa: &mut SSA<'a, O>, root: OpId, patterns: &Selection<'a, O, P>) -> Result<(), mlircontext::Error> {
    loop {
        let todo: Vec<OpId> = ssa.preorder(root).into_iter().filter(|o| *o != root && (Convert::has(ssa.op(*o)) || Illegal::has(ssa.op(*o)))).collect();
        let mut changed = false;
        let mut r = Rewriter::new(ssa);
        for op in todo {
            if !r.ssa.contains(op) {
                continue;
            }
            r.set_before(op);
            changed |= patterns.apply_one(&mut r, op);
        }
        if !changed {
            break;
        }
    }
    match ssa.preorder(root).into_iter().find(|o| *o != root && Target::<Illegal>::illegal(ssa, *o)) {
        Some(op) => Err(mlircontext::Error(alloc::format!("failed to legalize operation '{}'", ssa.name(op)))),
        None => Ok(()),
    }
}

// ---- type conversion (upstream `TypeConverter` and its materializations) ----
//
// A conversion's types are a type too (`TypeConversion`): no closure, no table. A pattern takes
// its operands as the conversion makes them (`Rewriter::converted_operand`: the value an
// unrealized cast was made of, else a new cast, upstream's target materialization) and gives
// results the old types where they changed (`Rewriter::replace_converted`, the source
// materialization); `apply_type_conversion` then bypasses the casts that come back to where
// they started.

/// The types a conversion makes of each type (upstream `TypeConverter::convertType`)
pub trait TypeConversion {
    /// The types `t` becomes (`None`: it cannot be converted)
    fn convert<'a>(t: &Type<'a>) -> Option<Vec<Type<'a>>>;

    /// The one type `t` becomes
    fn convert_one<'a>(t: &Type<'a>) -> Option<Type<'a>> {
        match Self::convert(t)?.as_slice() {
            [x] => Some(x.clone()),
            _ => None,
        }
    }

    /// Whether `t` stays itself
    fn is_legal(t: &Type<'_>) -> bool {
        Self::convert_one(t).as_ref() == Some(t)
    }
}

impl<'r, 'a, O: Registry + Contains<mlirformat::builtin::UnrealizedConversionCast<'a>>> Rewriter<'r, 'a, O> {
    /// `v` as a value of type `to`: itself, the value of that type an unrealized cast to `v` was
    /// made of, else a new cast at the insertion point
    pub fn materialize(&mut self, v: ValueId, to: Type<'a>) -> ValueId {
        let from = self.ssa.value_type(v).clone();
        if from == to {
            return v;
        }
        if let Some(c) = self.ssa.defining_op(v).filter(|d| self.ssa.is::<mlirformat::builtin::UnrealizedConversionCast<'a>>(*d))
            && let [src] = self.ssa.operands(c)
            && *self.ssa.value_type(*src) == to
        {
            return *src;
        }
        let parts = mlirformat::builtin::UnrealizedConversionCastParts { inputs: alloc::vec![v], input_types: alloc::vec![from], outputs: alloc::vec![to] };
        self.put(mlirformat::builtin::UnrealizedConversionCast::default(), mlirformat::builtin::UnrealizedConversionCast::state(parts, Vec::new(), None))
    }

    /// Operand `i` of `op` as conversion `T` makes it (`None`: its type does not convert to one)
    pub fn converted_operand<T: TypeConversion>(&mut self, op: OpId, i: usize) -> Option<ValueId> {
        let v = self.ssa.operand(op, i);
        let to = T::convert_one(self.ssa.value_type(v))?;
        Some(self.materialize(v, to))
    }

    /// The operands of `op` as conversion `T` makes them (upstream's adaptor, one to one)
    pub fn converted_operands<T: TypeConversion>(&mut self, op: OpId) -> Option<Vec<ValueId>> {
        (0..self.ssa.operands(op).len()).map(|i| self.converted_operand::<T>(op, i)).collect()
    }

    /// The type result `i` of `op` becomes under `T`
    pub fn converted_result<T: TypeConversion>(&self, op: OpId, i: usize) -> Option<Type<'a>> {
        T::convert_one(self.ssa.value_type(self.ssa.result(op, i)))
    }

    /// The arguments of `block` given the types conversion `T` makes of them, their uses taking
    /// the old types back through an unrealized cast at its start (upstream's signature conversion
    /// and its source materializations); `None`, and nothing changed, where one does not convert
    pub fn convert_block_args<T: TypeConversion>(&mut self, block: BlockId) -> Option<()> {
        self.convert_block_args_by(block, |t| T::convert_one(t))
    }

    /// As [`convert_block_args`](Self::convert_block_args), by the conversion `convert` (one of
    /// state the pattern has, upstream's type converter of options)
    pub fn convert_block_args_by(&mut self, block: BlockId, convert: impl Fn(&Type<'a>) -> Option<Type<'a>>) -> Option<()> {
        let args: Vec<ValueId> = self.ssa.args(block).to_vec();
        let to: Vec<Type<'a>> = args.iter().map(|a| convert(self.ssa.value_type(*a))).collect::<Option<_>>()?;
        let saved = self.at;
        for (a, t) in args.into_iter().zip(to) {
            let old = self.ssa.value_type(a).clone();
            if old == t {
                continue;
            }
            self.ssa.set_value_type(a, t.clone());
            if !self.ssa.has_uses(a) {
                continue;
            }
            self.at = Some(At::Start(block));
            let parts = mlirformat::builtin::UnrealizedConversionCastParts { inputs: alloc::vec![a], input_types: alloc::vec![t], outputs: alloc::vec![old] };
            let c = self.create(mlirformat::builtin::UnrealizedConversionCast::default(), mlirformat::builtin::UnrealizedConversionCast::state(parts, Vec::new(), None));
            let r = self.ssa.result(c, 0);
            self.replace_uses_if(a, r, |u| u.op != c);
        }
        self.at = saved;
        Some(())
    }

    /// `op` replaced by `with`, each cast back to the type of the result it replaces where that
    /// changed
    pub fn replace_converted(&mut self, op: OpId, with: &[ValueId]) {
        let olds: Vec<Type<'a>> = self.ssa.results(op).iter().map(|r| self.ssa.value_type(*r).clone()).collect();
        let vals: Vec<ValueId> = with.iter().zip(olds).map(|(v, t)| self.materialize(*v, t)).collect();
        self.replace_op(op, &vals);
    }
}

/// [`apply_partial_conversion`], then the unrealized casts it made that come back to the types
/// they started from bypassed and erased (the casts there were before stay as they were)
pub fn apply_type_conversion<'a, O: Registry + Contains<mlirformat::builtin::UnrealizedConversionCast<'a>>, P: Patterns<'a, O>, Convert: OpSet<O>, Illegal: OpSet<O>>(ssa: &mut SSA<'a, O>, root: OpId, patterns: &Selection<'a, O, P>) -> Result<(), mlircontext::Error> {
    let is_cast = |s: &SSA<'a, O>, o: OpId| s.is::<mlirformat::builtin::UnrealizedConversionCast<'a>>(o);
    let before: alloc::collections::BTreeSet<OpId> = ssa.preorder(root).filter(|o| is_cast(ssa, *o)).collect();
    let result = apply_partial_conversion::<O, P, Convert, Illegal>(ssa, root, patterns);
    let made: Vec<OpId> = ssa.preorder(root).filter(|o| is_cast(ssa, *o) && !before.contains(o)).collect();
    crate::transforms::reconcile_casts(ssa, &made);
    result
}
