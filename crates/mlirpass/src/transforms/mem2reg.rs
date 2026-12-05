//! `mem2reg` (upstream `Mem2Reg.cpp`): the memory slots of allocations whose every use can go are
//! promoted to SSA values. Each op takes its part through the memory slot interfaces mlirpass
//! defines (`PromotableAllocationOpInterface`, `PromotableMemOpInterface`,
//! `PromotableOpInterface`, `PromotableAliaserInterface`, `PromotableRegionOpInterface`), reached
//! by their `which_*` / `visit_*` (the dialect enums' `match`).
//!
//! The `region-simplify` option is read and does nothing, as upstream's (`Mem2Reg.cpp` never
//! looks at `enableRegionSimplification`).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{BlockId, Def, Error, OpId, RegionId, Use, ValueId, SSA};
use mlirformat::{Deletion, MemorySlot};
use moremath::Executor;

use crate::analysis::{has_ssa_dominance, DataLayout, Dominance};
use crate::interfaces::*;
use crate::pass::{Options, Pass};
use crate::rewrite::Rewriter;

/// `mem2reg`
pub struct Mem2Reg;

/// What mem2reg asks of a registry: the memory slot interfaces, and branches to pass the slot's
/// value along
pub trait Mem2RegRegistry<'a>: PromotableAllocationOpInterfaceRegistry<'a> + PromotableMemOpInterfaceRegistry<'a> + PromotableOpInterfaceRegistry<'a> + PromotableAliaserInterfaceRegistry<'a> + PromotableRegionOpInterfaceRegistry<'a> + mlirformat::BranchOpInterfaceOps<'a> {}

impl<'a, O> Mem2RegRegistry<'a> for O where O: PromotableAllocationOpInterfaceRegistry<'a> + PromotableMemOpInterfaceRegistry<'a> + PromotableOpInterfaceRegistry<'a> + PromotableAliaserInterfaceRegistry<'a> + PromotableRegionOpInterfaceRegistry<'a> + mlirformat::BranchOpInterfaceOps<'a> {}

impl<'a, O: Mem2RegRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for Mem2Reg {
    const NAME: &'static str = "mem2reg";
    const OPTIONS: &'static [&'static str] = &["region-simplify"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, o: &Options<'_>, _: &X) -> Result<(), Error> {
        o.flag("region-simplify", true)?;
        // promotion adds block arguments and branch operands, never blocks or edges
        let dom = Dominance::new(ssa, op);
        for r in ssa.regions(op).to_vec() {
            if ssa.blocks(r).is_empty() {
                continue;
            }
            let mut allocators = Vec::new();
            collect_allocators(ssa, r, &mut allocators);
            promote_all(ssa, &dom, allocators);
        }
        Ok(())
    }
}

// ---- the interfaces, by the type of each op ----

/// What an interface method gives back
enum Ret<'a> {
    Bool(bool),
    Value(ValueId),
    Slots(Vec<MemorySlot<'a>>),
    Op(Option<OpId>),
    Deletion(Deletion),
    Regions(Vec<(RegionId, ValueId)>),
    Unit,
}

impl<'a> Ret<'a> {
    fn bool(self) -> bool {
        match self {
            Ret::Bool(b) => b,
            _ => unreachable!("a method answering bool"),
        }
    }

    fn value(self) -> ValueId {
        match self {
            Ret::Value(v) => v,
            _ => unreachable!("a method answering a value"),
        }
    }

    fn slots(self) -> Vec<MemorySlot<'a>> {
        match self {
            Ret::Slots(s) => s,
            _ => unreachable!("a method answering slots"),
        }
    }

    fn op(self) -> Option<OpId> {
        match self {
            Ret::Op(o) => o,
            _ => unreachable!("a method answering an op"),
        }
    }

    fn deletion(self) -> Deletion {
        match self {
            Ret::Deletion(d) => d,
            _ => unreachable!("a method answering a deletion"),
        }
    }

    fn regions(self) -> Vec<(RegionId, ValueId)> {
        match self {
            Ret::Regions(r) => r,
            _ => unreachable!("a method answering regions"),
        }
    }
}

/// A call of a `PromotableAllocationOpInterface` method
enum AllocCall<'x, 'r, 'a, O> {
    Slots(&'x SSA<'a, O>, OpId),
    Default(&'x mut Rewriter<'r, 'a, O>, OpId, &'x MemorySlot<'a>),
    BlockArg(&'x mut Rewriter<'r, 'a, O>, OpId, &'x MemorySlot<'a>, ValueId),
    Complete(&'x mut Rewriter<'r, 'a, O>, OpId, &'x MemorySlot<'a>, Option<ValueId>),
}

impl<'a, O: mlircontext::Registry> PromotableAllocationOpInterfaceVisitor<'a, O> for AllocCall<'_, '_, 'a, O> {
    type Out = Ret<'a>;

    fn visit<T: PromotableAllocationOpInterface<'a, O>>(self) -> Ret<'a> {
        match self {
            AllocCall::Slots(ssa, op) => Ret::Slots(T::get_promotable_slots(ssa, op)),
            AllocCall::Default(rw, op, slot) => Ret::Value(T::get_default_value(rw, op, slot)),
            AllocCall::BlockArg(rw, op, slot, arg) => {
                T::handle_block_argument(rw, op, slot, arg);
                Ret::Unit
            }
            AllocCall::Complete(rw, op, slot, default) => Ret::Op(T::handle_promotion_complete(rw, op, slot, default)),
        }
    }
}

/// A call of a `PromotableMemOpInterface` method
enum MemCall<'x, 'r, 'a, O> {
    StoresTo(&'x SSA<'a, O>, OpId, &'x MemorySlot<'a>),
    Stored(&'x mut Rewriter<'r, 'a, O>, OpId, &'x MemorySlot<'a>, ValueId),
    CanRemove(&'x SSA<'a, O>, OpId, &'x MemorySlot<'a>, &'x [Use], &'x mut Vec<Use>, &'x DataLayout),
    Remove(&'x mut Rewriter<'r, 'a, O>, OpId, &'x MemorySlot<'a>, &'x [Use], ValueId),
}

impl<'a, O: mlircontext::Registry> PromotableMemOpInterfaceVisitor<'a, O> for MemCall<'_, '_, 'a, O> {
    type Out = Ret<'a>;

    fn visit<T: PromotableMemOpInterface<'a, O>>(self) -> Ret<'a> {
        match self {
            MemCall::StoresTo(ssa, op, slot) => Ret::Bool(T::stores_to(ssa, op, slot)),
            MemCall::Stored(rw, op, slot, reaching) => Ret::Value(T::get_stored(rw, op, slot, reaching)),
            MemCall::CanRemove(ssa, op, slot, blocking, new, layout) => Ret::Bool(T::can_uses_be_removed(ssa, op, slot, blocking, new, layout)),
            MemCall::Remove(rw, op, slot, blocking, reaching) => Ret::Deletion(T::remove_blocking_uses(rw, op, slot, blocking, reaching)),
        }
    }
}

/// A call of a `PromotableOpInterface` method
enum OpCall<'x, 'r, 'a, O> {
    CanRemove(&'x SSA<'a, O>, OpId, &'x [Use], &'x mut Vec<Use>, &'x DataLayout),
    Remove(&'x mut Rewriter<'r, 'a, O>, OpId, &'x [Use]),
    RequiresReplaced(&'x SSA<'a, O>, OpId),
    VisitReplaced(&'x mut Rewriter<'r, 'a, O>, OpId, &'x [(OpId, ValueId)]),
}

impl<'a, O: mlircontext::Registry> PromotableOpInterfaceVisitor<'a, O> for OpCall<'_, '_, 'a, O> {
    type Out = Ret<'a>;

    fn visit<T: PromotableOpInterface<'a, O>>(self) -> Ret<'a> {
        match self {
            OpCall::CanRemove(ssa, op, blocking, new, layout) => Ret::Bool(T::can_uses_be_removed(ssa, op, blocking, new, layout)),
            OpCall::Remove(rw, op, blocking) => Ret::Deletion(T::remove_blocking_uses(rw, op, blocking)),
            OpCall::RequiresReplaced(ssa, op) => Ret::Bool(T::requires_replaced_values(ssa, op)),
            OpCall::VisitReplaced(rw, op, replaced) => {
                T::visit_replaced_values(rw, op, replaced);
                Ret::Unit
            }
        }
    }
}

/// A call of a `PromotableAliaserInterface` method
enum AliasCall<'x, 'r, 'a, O> {
    Aliases(&'x SSA<'a, O>, OpId, usize, &'x MemorySlot<'a>),
    ToAlias(&'x mut Rewriter<'r, 'a, O>, OpId, &'x MemorySlot<'a>, &'x MemorySlot<'a>, ValueId),
    ToSlot(&'x mut Rewriter<'r, 'a, O>, OpId, &'x MemorySlot<'a>, &'x MemorySlot<'a>, ValueId, ValueId),
}

impl<'a, O: mlircontext::Registry> PromotableAliaserInterfaceVisitor<'a, O> for AliasCall<'_, '_, 'a, O> {
    type Out = Ret<'a>;

    fn visit<T: PromotableAliaserInterface<'a, O>>(self) -> Ret<'a> {
        match self {
            AliasCall::Aliases(ssa, op, i, parent) => Ret::Slots(T::get_promotable_slot_aliases(ssa, op, (op, i), parent)),
            AliasCall::ToAlias(rw, op, parent, alias, v) => Ret::Value(T::project_to_alias(rw, op, parent, alias, v)),
            AliasCall::ToSlot(rw, op, parent, alias, v, reaching) => Ret::Value(T::project_to_slot(rw, op, parent, alias, v, reaching)),
        }
    }
}

/// A call of a `PromotableRegionOpInterface` method
enum RegionCall<'x, 'r, 'a, O> {
    Promotable(&'x SSA<'a, O>, OpId, &'x MemorySlot<'a>, RegionId, bool),
    Setup(&'x mut Rewriter<'r, 'a, O>, OpId, &'x MemorySlot<'a>, ValueId, bool),
    Finalize(&'x mut Rewriter<'r, 'a, O>, OpId, &'x MemorySlot<'a>, ValueId, bool, &'x BTreeMap<BlockId, Option<ValueId>>),
}

impl<'a, O: mlircontext::Registry> PromotableRegionOpInterfaceVisitor<'a, O> for RegionCall<'_, '_, 'a, O> {
    type Out = Ret<'a>;

    fn visit<T: PromotableRegionOpInterface<'a, O>>(self) -> Ret<'a> {
        match self {
            RegionCall::Promotable(ssa, op, slot, region, stores) => Ret::Bool(T::is_region_promotable(ssa, op, slot, region, stores)),
            RegionCall::Setup(rw, op, slot, reaching, stores) => Ret::Regions(T::setup_promotion(rw, op, slot, reaching, stores)),
            RegionCall::Finalize(rw, op, slot, reaching, stores, at_end) => Ret::Value(T::finalize_promotion(rw, op, slot, reaching, stores, at_end)),
        }
    }
}

fn is_mem_op<'a, O: Mem2RegRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    which_promotable_mem_op_interface(ssa, op).is_some()
}

fn stores_to<'a, O: Mem2RegRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
    which_promotable_mem_op_interface(ssa, op).is_some_and(|w| visit_promotable_mem_op_interface(w, MemCall::StoresTo(ssa, op, slot)).bool())
}

fn slots<'a, O: Mem2RegRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<MemorySlot<'a>>> {
    which_promotable_allocation_op_interface(ssa, op).map(|w| visit_promotable_allocation_op_interface(w, AllocCall::Slots(ssa, op)).slots())
}

// ---- the IR around ----

fn op_region<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> Option<RegionId> {
    ssa.parent_block(op).and_then(|b| ssa.block_parent(b))
}

fn value_region<O: mlircontext::Registry>(ssa: &SSA<'_, O>, v: ValueId) -> Option<RegionId> {
    match ssa.def(v) {
        Def::Result(op, _) => op_region(ssa, op),
        Def::Arg(b, _) => ssa.block_parent(b),
        Def::Forward => None,
    }
}

/// The ops using `v`, and those using their results, on and on: each after the ops it uses
/// (upstream `getForwardSlice`)
pub(super) fn forward_slice<O: mlircontext::Registry>(ssa: &SSA<'_, O>, v: ValueId) -> Vec<OpId> {
    let mut post = Vec::new();
    let mut seen = BTreeSet::new();
    let mut stack: Vec<(OpId, bool)> = ssa.uses(v).iter().rev().map(|u| (u.op, false)).collect();
    while let Some((op, done)) = stack.pop() {
        if done {
            post.push(op);
            continue;
        }
        if !seen.insert(op) {
            continue;
        }
        stack.push((op, true));
        for r in ssa.results(op).iter().rev() {
            stack.extend(ssa.uses(*r).iter().rev().filter(|u| !seen.contains(&u.op)).map(|u| (u.op, false)));
        }
    }
    post.reverse();
    post
}

/// The successor operands of edge `index` of branch `term` (`None` when `term` is no branch)
fn edge<'a, O: Mem2RegRegistry<'a>>(ssa: &SSA<'a, O>, term: OpId, index: u32) -> Option<mlirformat::SuccessorOperands<'a>> {
    mlirformat::successor_operands(ssa, term, index)
}

/// The operands of the edge's group with `edit` done at the edge's own (positions in them), and
/// the slice's new size where the edge is a slice of the group (`cf.switch`'s cases): its segment
/// attribute resized too, as upstream's `MutableOperandRange` does
fn edit_edge<'a, O: Mem2RegRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, term: OpId, s: &mlirformat::SuccessorOperands<'a>, edit: impl FnOnce(&mut Vec<ValueId>, usize)) {
    let mut group = rw.ssa().operand_group(term, s.group).to_vec();
    let start = rw.ssa().group_range(term, mlircontext::Part::Operands, s.group).start;
    let before = group.len();
    edit(&mut group, s.operands.start - start);
    let grown = group.len() as i64 - before as i64;
    let segments = s.split.as_ref().and_then(|(name, k)| {
        let mut parts = mlirformat::Registry::prop(rw.ssa().op(term), name)?.dense_values()?;
        *parts.get_mut(*k)? += grown;
        Some((name.clone(), parts))
    });
    rw.modify(term, |ssa| {
        ssa.set_operand_group(term, s.group, &group);
        if let Some((name, parts)) = segments {
            let _ = ssa.update_op(term, |o| mlirformat::Registry::set_prop(o, &name, Some(mlircontext::Attribute::dense_i32(&parts))));
        }
    });
}

/// Adds `v` to the operands edge `index` of `term` passes
fn append_edge_operand<'a, O: Mem2RegRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, term: OpId, index: u32, v: ValueId) {
    let Some(s) = edge(rw.ssa(), term, index) else { return };
    let len = s.operands.len();
    edit_edge(rw, term, &s, |group, at| group.insert(at + len, v));
}

/// Takes away operand `k` of those edge `index` of `term` passes
fn erase_edge_operand<'a, O: Mem2RegRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, term: OpId, index: u32, k: usize) {
    let Some(s) = edge(rw.ssa(), term, index) else { return };
    edit_edge(rw, term, &s, |group, at| {
        group.remove(at + k);
    });
}

/// The number of block arguments edge `index` of `term` gives (those it makes and those it passes)
fn edge_len<'a, O: Mem2RegRegistry<'a>>(ssa: &SSA<'a, O>, term: OpId, index: u32) -> Option<usize> {
    edge(ssa, term, index).map(|s| s.produced + s.operands.len())
}

/// The block and argument operand `index` of branch `op` goes to
fn successor_of_operand<'a, O: Mem2RegRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, index: usize) -> Option<(BlockId, usize)> {
    ssa.successors(op).iter().enumerate().find_map(|(i, s)| {
        let r = mlirformat::successor_operands(ssa, op, i as u32)?;
        r.operands.contains(&index).then(|| (*s, r.produced + index - r.operands.start))
    })
}

/// Each block's immediate dominator in `region` (the entry, and blocks not reached, have none)
fn idoms<O: mlircontext::Registry>(ssa: &SSA<'_, O>, dom: &Dominance, region: RegionId) -> BTreeMap<BlockId, BlockId> {
    let mut idom = BTreeMap::new();
    for b in ssa.blocks(region) {
        for c in dom.children(region, *b) {
            idom.insert(c, *b);
        }
    }
    idom
}

/// The blocks of `region` in preorder of the dominator tree: each after those dominating it
fn by_dominance<O: mlircontext::Registry>(ssa: &SSA<'_, O>, dom: &Dominance, region: RegionId) -> Vec<BlockId> {
    let mut out = Vec::new();
    let mut stack = vec![ssa.blocks(region)[0]];
    while let Some(b) = stack.pop() {
        out.push(b);
        stack.extend(dom.children(region, b).into_iter().rev());
    }
    out
}

// ---- the analysis ----

/// The ops that allocate memory slots in `region`, those of nested regions first
fn collect_allocators<'a, O: Mem2RegRegistry<'a>>(ssa: &SSA<'a, O>, region: RegionId, out: &mut Vec<OpId>) {
    for block in ssa.blocks(region) {
        for op in ssa.block_ops(*block) {
            for r in ssa.regions(op) {
                collect_allocators(ssa, *r, out);
            }
            if which_promotable_allocation_op_interface(ssa, op).is_some() {
                out.push(op);
            }
        }
    }
}

#[derive(Clone)]
struct Alias<'a> {
    slot: MemorySlot<'a>,
    op: OpId,
    operand: usize,
}

/// What the analysis of a slot finds (upstream `MemorySlotPromotionInfo`)
#[derive(Default)]
struct Info<'a> {
    merge_points: BTreeSet<BlockId>,
    /// The blocking uses of each op, region by region
    blocking: Vec<(RegionId, Vec<(OpId, Vec<Use>)>)>,
    /// The regions to promote in, and whether the slot is stored to in them
    regions: BTreeMap<RegionId, bool>,
    aliases: Vec<(ValueId, Alias<'a>)>,
    visit_replaced: bool,
}

impl<'a> Info<'a> {
    fn uses_of(&mut self, region: RegionId, op: OpId) -> &mut Vec<Use> {
        let i = match self.blocking.iter().position(|(r, _)| *r == region) {
            Some(i) => i,
            None => {
                self.blocking.push((region, Vec::new()));
                self.blocking.len() - 1
            }
        };
        let users = &mut self.blocking[i].1;
        let j = match users.iter().position(|(o, _)| *o == op) {
            Some(j) => j,
            None => {
                users.push((op, Vec::new()));
                users.len() - 1
            }
        };
        &mut users[j].1
    }

    fn blocking_of(&self, region: RegionId, op: OpId) -> Option<&Vec<Use>> {
        self.blocking.iter().find(|(r, _)| *r == region)?.1.iter().find(|(o, _)| *o == op).map(|(_, u)| u)
    }

    fn alias(&self, ptr: ValueId) -> Option<&Alias<'a>> {
        self.aliases.iter().find(|(p, _)| *p == ptr).map(|(_, a)| a)
    }

    fn parent_slot(&self, root: &MemorySlot<'a>, ptr: ValueId) -> Option<MemorySlot<'a>> {
        if ptr == root.ptr {
            return Some(root.clone());
        }
        self.alias(ptr).map(|a| a.slot.clone())
    }

    /// The slot (the root or an alias) `op` uses
    fn op_slot<O: mlircontext::Registry>(&self, ssa: &SSA<'a, O>, root: &MemorySlot<'a>, op: OpId) -> MemorySlot<'a> {
        ssa.operands(op).iter().find_map(|v| self.parent_slot(root, *v)).unwrap_or_else(|| root.clone())
    }

    /// Whether `op` uses one slot only (the root or one alias)
    fn one_alias<O: mlircontext::Registry>(&self, ssa: &SSA<'a, O>, root: &MemorySlot<'a>, op: OpId) -> bool {
        let mut seen: Option<ValueId> = None;
        for v in ssa.operands(op) {
            let Some(s) = self.parent_slot(root, *v) else { continue };
            if seen.is_some_and(|p| p != s.ptr) {
                return false;
            }
            seen = Some(s.ptr);
        }
        true
    }

    /// The aliasers from `alias` up to the root: each with the slot it aliases and its alias
    fn chain<O: mlircontext::Registry>(&self, ssa: &SSA<'a, O>, root: &MemorySlot<'a>, alias: &MemorySlot<'a>) -> Vec<(OpId, MemorySlot<'a>, MemorySlot<'a>)> {
        let mut out = Vec::new();
        let mut at = alias.ptr;
        while at != root.ptr {
            let Some(a) = self.alias(at) else { break };
            let through = ssa.operands(a.op)[a.operand];
            let Some(parent) = self.parent_slot(root, through) else { break };
            out.push((a.op, parent, a.slot.clone()));
            at = through;
        }
        out
    }
}

fn promote_all<'a, O: Mem2RegRegistry<'a>>(ssa: &mut SSA<'a, O>, dom: &Dominance, mut work: Vec<OpId>) {
    loop {
        let mut next = Vec::new();
        let mut round = false;
        for alloc in work {
            let mut changed = false;
            let layout = DataLayout::closest(ssa, alloc);
            for slot in slots(ssa, alloc).unwrap_or_default() {
                if ssa.uses(slot.ptr).is_empty() {
                    continue;
                }
                let Some(info) = analyze(ssa, dom, &slot, &layout) else { continue };
                let promoter = Promoter { dom, alloc, slot: &slot, info, default: None, reaching: BTreeMap::new(), replaced: Vec::new(), at_end: BTreeMap::new(), post_order: Vec::new(), erase: Vec::new(), rw: Rewriter::new(ssa) };
                if let Some(new) = promoter.promote() {
                    next.push(new);
                }
                changed = true;
                break;
            }
            if !changed {
                next.push(alloc);
            }
            round |= changed;
        }
        if !round {
            return;
        }
        work = next;
    }
}

/// Whether `slot` can be promoted, and what that takes (upstream `MemorySlotPromotionAnalyzer`)
fn analyze<'a, O: Mem2RegRegistry<'a>>(ssa: &SSA<'a, O>, dom: &Dominance, slot: &MemorySlot<'a>, layout: &DataLayout) -> Option<Info<'a>> {
    let mut info = Info::default();
    blocking_uses(ssa, slot, layout, &mut info)?;
    let mut defining: BTreeMap<RegionId, BTreeSet<BlockId>> = BTreeMap::new();
    let ptrs: Vec<(ValueId, MemorySlot<'a>)> = core::iter::once((slot.ptr, slot.clone())).chain(info.aliases.iter().map(|(p, a)| (*p, a.slot.clone()))).collect();
    for (ptr, s) in &ptrs {
        for u in ssa.uses(*ptr) {
            if stores_to(ssa, u.op, s)
                && let Some(blk) = ssa.parent_block(u.op)
                && let Some(r) = ssa.block_parent(blk)
            {
                defining.entry(r).or_default().insert(blk);
            }
        }
    }
    for (region, stores) in &info.regions {
        if *stores
            && let Some(op) = ssa.region_parent(*region)
            && let Some(blk) = ssa.parent_block(op)
            && let Some(r) = ssa.block_parent(blk)
        {
            defining.entry(r).or_default().insert(blk);
        }
    }
    for (region, blocks) in &defining {
        info.merge_points.extend(merge_points(ssa, dom, *region, blocks));
    }
    let usable = info.merge_points.iter().all(|m| ssa.preds(*m).iter().all(|u| edge(ssa, u.op, u.index).is_some()));
    usable.then_some(info)
}

/// The uses of the slot (and its aliases) that must go, op by op, and the regions to promote in
fn blocking_uses<'a, O: Mem2RegRegistry<'a>>(ssa: &SSA<'a, O>, slot: &MemorySlot<'a>, layout: &DataLayout, info: &mut Info<'a>) -> Option<()> {
    let home = value_region(ssa, slot.ptr)?;
    if !has_ssa_dominance(ssa, home) {
        return None;
    }
    for u in ssa.uses(slot.ptr) {
        let r = op_region(ssa, u.op)?;
        info.uses_of(r, u.op).push(*u);
    }
    let (mut with_use, mut with_store) = (Vec::new(), Vec::new());
    for user in forward_slice(ssa, slot.ptr) {
        let Some(region) = op_region(ssa, user) else { continue };
        let Some(mut uses) = info.blocking_of(region, user).cloned() else { continue };
        uses.sort_by_key(|u| u.index);
        if let Some(w) = which_promotable_aliaser_interface(ssa, user) {
            for i in 0..ssa.operands(user).len() {
                let Some(parent) = info.parent_slot(slot, ssa.operands(user)[i]) else { continue };
                for alias in visit_promotable_aliaser_interface(w, AliasCall::Aliases(ssa, user, i, &parent)).slots() {
                    if info.alias(alias.ptr).is_none() {
                        info.aliases.push((alias.ptr, Alias { slot: alias, op: user, operand: i }));
                    }
                }
            }
        }
        let mut new = Vec::new();
        if let Some(w) = which_promotable_mem_op_interface(ssa, user) {
            if !info.one_alias(ssa, slot, user) {
                return None;
            }
            let s = info.op_slot(ssa, slot, user);
            if !visit_promotable_mem_op_interface(w, MemCall::CanRemove(ssa, user, &s, &uses, &mut new, layout)).bool() {
                return None;
            }
            let at = if stores_to(ssa, user, &s) { &mut with_store } else { &mut with_use };
            if !at.contains(&region) {
                at.push(region);
            }
        } else {
            let w = which_promotable_op_interface(ssa, user)?;
            if !visit_promotable_op_interface(w, OpCall::CanRemove(ssa, user, &uses, &mut new, layout)).bool() {
                return None;
            }
            if !with_use.contains(&region) {
                with_use.push(region);
            }
            info.visit_replaced |= visit_promotable_op_interface(w, OpCall::RequiresReplaced(ssa, user)).bool();
        }
        for u in new {
            let r = op_region(ssa, u.op)?;
            info.uses_of(r, u.op).push(u);
        }
    }
    for (from, stores) in [(with_store, true), (with_use, false)] {
        let mut work = from;
        while let Some(region) = work.pop() {
            if region == home || info.regions.contains_key(&region) {
                continue;
            }
            info.regions.insert(region, stores);
            let op = ssa.region_parent(region)?;
            let w = which_promotable_region_op_interface(ssa, op)?;
            if !visit_promotable_region_op_interface(w, RegionCall::Promotable(ssa, op, slot, region, stores)).bool() {
                return None;
            }
            work.push(op_region(ssa, op)?);
        }
    }
    Some(())
}

/// The blocks of `region` where the slot's values from `defining` meet: the iterated dominance
/// frontier of the blocks that store to it
fn merge_points<O: mlircontext::Registry>(ssa: &SSA<'_, O>, dom: &Dominance, region: RegionId, defining: &BTreeSet<BlockId>) -> BTreeSet<BlockId> {
    if ssa.blocks(region).len() == 1 {
        return BTreeSet::new();
    }
    let idom = idoms(ssa, dom, region);
    let entry = ssa.blocks(region)[0];
    let reachable = |b: BlockId| b == entry || idom.contains_key(&b);
    let mut frontier: BTreeMap<BlockId, BTreeSet<BlockId>> = BTreeMap::new();
    for b in ssa.blocks(region).iter().copied().filter(|b| reachable(*b)) {
        let preds: Vec<BlockId> = ssa.preds(b).iter().filter_map(|u| ssa.parent_block(u.op)).filter(|p| reachable(*p)).collect();
        if preds.len() < 2 {
            continue;
        }
        let up = idom.get(&b).copied();
        for p in preds {
            let mut runner = Some(p);
            while let Some(r) = runner.filter(|r| Some(*r) != up) {
                frontier.entry(r).or_default().insert(b);
                runner = idom.get(&r).copied();
            }
        }
    }
    let mut merge = BTreeSet::new();
    let mut work: Vec<BlockId> = defining.iter().copied().collect();
    let mut queued = defining.clone();
    while let Some(x) = work.pop() {
        for y in frontier.get(&x).into_iter().flatten() {
            if merge.insert(*y) && queued.insert(*y) {
                work.push(*y);
            }
        }
    }
    merge
}

// ---- the promotion ----

/// Promotes one slot (upstream `MemorySlotPromoter`)
struct Promoter<'s, 'r, 'a, O> {
    dom: &'s Dominance,
    alloc: OpId,
    slot: &'s MemorySlot<'a>,
    info: Info<'a>,
    default: Option<ValueId>,
    /// The slot's value at each blocking memory op
    reaching: BTreeMap<OpId, Option<ValueId>>,
    /// The value each store put in place of the slot's
    replaced: Vec<(OpId, ValueId)>,
    at_end: BTreeMap<BlockId, Option<ValueId>>,
    post_order: Vec<RegionId>,
    erase: Vec<OpId>,
    rw: Rewriter<'r, 'a, O>,
}

impl<'a, O: Mem2RegRegistry<'a>> Promoter<'_, '_, 'a, O> {
    fn promote(mut self) -> Option<OpId> {
        let home = value_region(self.rw.ssa(), self.slot.ptr).expect("a placed slot");
        self.promote_region(home, None);
        if self.info.visit_replaced {
            for region in self.post_order.clone() {
                self.visit_replaced(region);
            }
        }
        for region in self.post_order.clone() {
            self.remove_blocking_uses(region);
        }
        self.remove_unused();
        let w = which_promotable_allocation_op_interface(self.rw.ssa(), self.alloc).expect("an allocator");
        visit_promotable_allocation_op_interface(w, AllocCall::Complete(&mut self.rw, self.alloc, self.slot, self.default)).op()
    }

    /// The slot's value where nothing stored to it, made once at the start of its region
    fn default(&mut self) -> ValueId {
        if let Some(d) = self.default {
            return d;
        }
        let ip = self.rw.insertion();
        let home = value_region(self.rw.ssa(), self.slot.ptr).expect("a placed slot");
        let entry = self.rw.ssa().blocks(home)[0];
        self.rw.set_start(entry);
        let w = which_promotable_allocation_op_interface(self.rw.ssa(), self.alloc).expect("an allocator");
        let d = visit_promotable_allocation_op_interface(w, AllocCall::Default(&mut self.rw, self.alloc, self.slot)).value();
        if let Some(ip) = ip {
            self.rw.set_insertion(ip);
        }
        self.default = Some(d);
        d
    }

    fn reaching_or_default(&mut self, def: Option<ValueId>) -> ValueId {
        match def {
            Some(v) => v,
            None => self.default(),
        }
    }

    fn project_to_alias(&mut self, op: OpId, parent: &MemorySlot<'a>, alias: &MemorySlot<'a>, v: ValueId) -> ValueId {
        let w = which_promotable_aliaser_interface(self.rw.ssa(), op).expect("an aliaser");
        visit_promotable_aliaser_interface(w, AliasCall::ToAlias(&mut self.rw, op, parent, alias, v)).value()
    }

    /// The root's value `value` as alias `alias` sees it
    fn to_alias(&mut self, value: ValueId, alias: &MemorySlot<'a>) -> ValueId {
        let chain = self.info.chain(self.rw.ssa(), self.slot, alias);
        let mut v = value;
        for (op, parent, a) in chain.iter().rev() {
            v = self.project_to_alias(*op, parent, a, v);
        }
        v
    }

    /// Alias `alias`'s value `value` as the root's, the root's value having been `reaching`
    fn to_slot(&mut self, value: ValueId, alias: &MemorySlot<'a>, reaching: ValueId) -> ValueId {
        let chain = self.info.chain(self.rw.ssa(), self.slot, alias);
        let mut per_step = vec![reaching; chain.len()];
        let mut cur = reaching;
        for (i, (op, parent, a)) in chain.iter().enumerate().rev() {
            per_step[i] = cur;
            cur = self.project_to_alias(*op, parent, a, cur);
        }
        let mut v = value;
        for ((op, parent, a), r) in chain.iter().zip(per_step) {
            let w = which_promotable_aliaser_interface(self.rw.ssa(), *op).expect("an aliaser");
            v = visit_promotable_aliaser_interface(w, AliasCall::ToSlot(&mut self.rw, *op, parent, a, v, r)).value();
        }
        v
    }

    fn promote_block(&mut self, block: BlockId, mut def: Option<ValueId>) -> Option<ValueId> {
        let ops: Vec<OpId> = self.rw.ssa().block_ops(block).collect();
        for op in ops {
            if let Some(w) = which_promotable_mem_op_interface(self.rw.ssa(), op) {
                if op_region(self.rw.ssa(), op).is_some_and(|r| self.info.blocking_of(r, op).is_some()) {
                    self.reaching.entry(op).or_insert(def);
                }
                let s = self.info.op_slot(self.rw.ssa(), self.slot, op);
                if stores_to(self.rw.ssa(), op, &s) {
                    let root = self.reaching_or_default(def);
                    self.rw.set_before(op);
                    let at_store = if s.ptr != self.slot.ptr { self.to_alias(root, &s) } else { root };
                    let mut stored = visit_promotable_mem_op_interface(w, MemCall::Stored(&mut self.rw, op, &s, at_store)).value();
                    match self.replaced.iter_mut().find(|(o, _)| *o == op) {
                        Some(e) => e.1 = stored,
                        None => self.replaced.push((op, stored)),
                    }
                    if s.ptr != self.slot.ptr {
                        stored = self.to_slot(stored, &s, root);
                    }
                    def = Some(stored);
                }
            }
            if let Some(w) = which_promotable_region_op_interface(self.rw.ssa(), op) {
                let wanted: Vec<bool> = self.rw.ssa().regions(op).iter().filter_map(|r| self.info.regions.get(r).copied()).collect();
                if wanted.is_empty() {
                    continue;
                }
                let stores = wanted.contains(&true);
                let root = self.reaching_or_default(def);
                let process = visit_promotable_region_op_interface(w, RegionCall::Setup(&mut self.rw, op, self.slot, root, stores)).regions();
                for (r, entry) in process {
                    if self.info.regions.contains_key(&r) {
                        self.promote_region(r, Some(entry));
                    }
                }
                self.rw.set_after(op);
                let at_end = core::mem::take(&mut self.at_end);
                def = Some(visit_promotable_region_op_interface(w, RegionCall::Finalize(&mut self.rw, op, self.slot, root, stores, &at_end)).value());
                self.at_end = at_end;
            }
        }
        self.at_end.insert(block, def);
        def
    }

    fn promote_region(&mut self, region: RegionId, def: Option<ValueId>) {
        let blocks = self.rw.ssa().blocks(region).to_vec();
        if blocks.len() == 1 {
            self.promote_block(blocks[0], def);
            self.post_order.push(region);
            return;
        }
        let mut stack = vec![(blocks[0], def)];
        while let Some((block, mut def)) = stack.pop() {
            if self.info.merge_points.contains(&block) {
                let loc = self.rw.ssa().value_loc(self.slot.ptr).cloned();
                let elem = self.slot.elem.clone();
                def = Some(self.rw.add_arg(block, elem, loc));
            }
            def = self.promote_block(block, def);
            if let Some(t) = self.rw.ssa().last_op(block) {
                let succs = self.rw.ssa().successors(t).to_vec();
                for (i, s) in succs.into_iter().enumerate() {
                    if self.info.merge_points.contains(&s) && edge(self.rw.ssa(), t, i as u32).is_some() {
                        let v = self.reaching_or_default(def);
                        def = Some(v);
                        append_edge_operand(&mut self.rw, t, i as u32, v);
                    }
                }
            }
            stack.extend(self.dom.children(region, block).into_iter().map(|c| (c, def)));
        }
        self.post_order.push(region);
    }

    fn visit_replaced(&mut self, region: RegionId) {
        let Some((_, users)) = self.info.blocking.iter().find(|(r, _)| *r == region) else { return };
        for (op, _) in users.clone() {
            if is_mem_op(self.rw.ssa(), op) {
                continue;
            }
            let Some(w) = which_promotable_op_interface(self.rw.ssa(), op) else { continue };
            if !visit_promotable_op_interface(w, OpCall::RequiresReplaced(self.rw.ssa(), op)).bool() {
                continue;
            }
            self.rw.set_after(op);
            let replaced = self.replaced.clone();
            visit_promotable_op_interface(w, OpCall::VisitReplaced(&mut self.rw, op, &replaced));
        }
    }

    fn remove_blocking_uses(&mut self, region: RegionId) {
        let Some((_, users)) = self.info.blocking.iter().find(|(r, _)| *r == region) else { return };
        let users = users.clone();
        let Some(&(first, _)) = users.first() else { return };
        let Some(now) = op_region(self.rw.ssa(), first) else { return };
        let order = by_dominance(self.rw.ssa(), self.dom, now);
        let mut ops: Vec<OpId> = users.iter().map(|(o, _)| *o).collect();
        {
            let ssa = self.rw.ssa();
            let rank = |o: &OpId| order.iter().position(|x| Some(*x) == ssa.parent_block(*o)).unwrap_or(usize::MAX);
            ops.sort_by(|x, y| {
                rank(x).cmp(&rank(y)).then_with(|| {
                    if x == y {
                        core::cmp::Ordering::Equal
                    } else if ssa.is_before(*x, *y) {
                        core::cmp::Ordering::Less
                    } else {
                        core::cmp::Ordering::Greater
                    }
                })
            });
        }
        for op in ops.into_iter().rev() {
            let mut uses = users.iter().find(|(o, _)| *o == op).map(|(_, u)| u.clone()).unwrap_or_default();
            uses.sort_by_key(|u| u.index);
            let kind = if let Some(w) = which_promotable_mem_op_interface(self.rw.ssa(), op) {
                let reaching = self.reaching.get(&op).copied().flatten();
                let root = self.reaching_or_default(reaching);
                self.rw.set_after(op);
                let s = self.info.op_slot(self.rw.ssa(), self.slot, op);
                let at_use = if s.ptr != self.slot.ptr { self.to_alias(root, &s) } else { root };
                visit_promotable_mem_op_interface(w, MemCall::Remove(&mut self.rw, op, &s, &uses, at_use)).deletion()
            } else {
                let w = which_promotable_op_interface(self.rw.ssa(), op).expect("a promotable user");
                self.rw.set_after(op);
                visit_promotable_op_interface(w, OpCall::Remove(&mut self.rw, op, &uses)).deletion()
            };
            if kind == Deletion::Delete && !self.erase.contains(&op) {
                self.erase.push(op);
            }
        }
    }

    /// Takes away the merge point arguments nothing needs; hands those it keeps to the allocator
    fn remove_unused(&mut self) {
        let merge: Vec<BlockId> = self.info.merge_points.iter().copied().collect();
        let last_arg = |ssa: &SSA<'a, O>, m: BlockId| *ssa.args(m).last().expect("a merge point argument");
        let mut unused: BTreeSet<ValueId> = BTreeSet::new();
        let mut used: Vec<ValueId> = Vec::new();
        for m in &merge {
            let arg = last_arg(self.rw.ssa(), *m);
            if self.definitely_used(arg) {
                used.push(arg);
            } else {
                unused.insert(arg);
            }
        }
        while let Some(arg) = used.pop() {
            let Def::Arg(m, _) = self.rw.ssa().def(arg) else { unreachable!("a block argument") };
            let n = self.rw.ssa().args(m).len();
            for u in self.rw.ssa().preds(m).to_vec() {
                if edge_len(self.rw.ssa(), u.op, u.index).is_some_and(|l| l + 1 == n) {
                    let d = self.default();
                    append_edge_operand(&mut self.rw, u.op, u.index, d);
                }
                let Some(s) = edge(self.rw.ssa(), u.op, u.index) else { continue };
                let v = self.rw.ssa().operands(u.op)[s.operands.start + (n - 1 - s.produced)];
                if unused.remove(&v) {
                    used.push(v);
                }
            }
            self.rw.set_start(m);
            let w = which_promotable_allocation_op_interface(self.rw.ssa(), self.alloc).expect("an allocator");
            visit_promotable_allocation_op_interface(w, AllocCall::BlockArg(&mut self.rw, self.alloc, self.slot, arg));
        }
        for op in core::mem::take(&mut self.erase) {
            self.rw.erase_op(op);
        }
        for arg in &unused {
            let Def::Arg(m, _) = self.rw.ssa().def(*arg) else { unreachable!("a block argument") };
            let n = self.rw.ssa().args(m).len();
            for u in self.rw.ssa().preds(m).to_vec() {
                if edge_len(self.rw.ssa(), u.op, u.index) == Some(n) {
                    let s = edge(self.rw.ssa(), u.op, u.index).expect("a branch");
                    erase_edge_operand(&mut self.rw, u.op, u.index, n - 1 - s.produced);
                }
            }
        }
        for arg in unused {
            let Def::Arg(m, _) = self.rw.ssa().def(arg) else { unreachable!("a block argument") };
            let n = self.rw.ssa().args(m).len();
            self.rw.erase_arg(m, n - 1);
        }
    }

    /// Whether merge point argument `arg` has a use other than passing itself to a merge point
    fn definitely_used(&self, arg: ValueId) -> bool {
        let ssa = self.rw.ssa();
        ssa.uses(arg).iter().any(|u| {
            if self.erase.contains(&u.op) {
                return false;
            }
            let Some((block, at)) = successor_of_operand(ssa, u.op, u.index as usize) else { return true };
            !self.info.merge_points.contains(&block) || at + 1 != ssa.args(block).len()
        })
    }
}
