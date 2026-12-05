//! `sroa` (upstream `SROA.cpp`): the memory slots of aggregates whose every use can be made to
//! use their parts are split into one slot per part used, over and over while one splits. Each op
//! takes its part through the interfaces mlirpass defines (`DestructurableAllocationOpInterface`,
//! `DestructurableAccessorOpInterface`, `SafeMemorySlotAccessOpInterface`, and
//! `PromotableOpInterface` for the uses that must go), reached by their `which_*` / `visit_*`
//! (the dialect enums' `match`); the slot's type through `DestructurableTypeInterface`.

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Error, OpId, RegionId, Use, SSA};
use mlirformat::{Deletion, DestructurableMemorySlot, MemorySlot};
use moremath::Executor;

use super::mem2reg::forward_slice;
use crate::analysis::{DataLayout, Dominance};
use crate::interfaces::*;
use crate::pass::{Options, Pass};
use crate::rewrite::Rewriter;

/// `sroa`
pub struct Sroa;

/// What sroa asks of a registry: the interfaces of destructuring, and `PromotableOpInterface`
/// for the uses that must go
pub trait SroaRegistry<'a>: DestructurableAllocationOpInterfaceRegistry<'a> + DestructurableAccessorOpInterfaceRegistry<'a> + SafeMemorySlotAccessOpInterfaceRegistry<'a> + PromotableOpInterfaceRegistry<'a> {}

impl<'a, O> SroaRegistry<'a> for O where O: DestructurableAllocationOpInterfaceRegistry<'a> + DestructurableAccessorOpInterfaceRegistry<'a> + SafeMemorySlotAccessOpInterfaceRegistry<'a> + PromotableOpInterfaceRegistry<'a> {}

impl<'a, O: SroaRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for Sroa {
    const NAME: &'static str = "sroa";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        // destructuring adds ops, never blocks
        let dom = Dominance::new(ssa, op);
        let layout = DataLayout::closest(ssa, op);
        for r in ssa.regions(op).to_vec() {
            if ssa.blocks(r).is_empty() {
                continue;
            }
            let mut allocators = Vec::new();
            collect_allocators(ssa, r, &mut allocators);
            destructure_all(ssa, &dom, &layout, allocators);
        }
        Ok(())
    }
}

// ---- the interfaces, by the type of each op ----

/// What an interface method gives back
enum Ret<'a> {
    Bool(bool),
    Slots(Vec<DestructurableMemorySlot<'a>>),
    Subslots(Vec<(Attribute<'a>, MemorySlot<'a>)>),
    Op(Option<OpId>),
    Deletion(Deletion),
}

impl<'a> Ret<'a> {
    fn bool(self) -> bool {
        match self {
            Ret::Bool(b) => b,
            _ => unreachable!("a method answering bool"),
        }
    }

    fn slots(self) -> Vec<DestructurableMemorySlot<'a>> {
        match self {
            Ret::Slots(s) => s,
            _ => unreachable!("a method answering slots"),
        }
    }

    fn subslots(self) -> Vec<(Attribute<'a>, MemorySlot<'a>)> {
        match self {
            Ret::Subslots(s) => s,
            _ => unreachable!("a method answering subslots"),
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
}

/// A call of a `DestructurableAllocationOpInterface` method
enum AllocCall<'x, 'r, 'a, O> {
    Slots(&'x SSA<'a, O>, OpId, &'x DataLayout),
    Destructure(&'x mut Rewriter<'r, 'a, O>, OpId, &'x DestructurableMemorySlot<'a>, &'x [Attribute<'a>], &'x mut Vec<OpId>),
    Complete(&'x mut Rewriter<'r, 'a, O>, OpId, &'x DestructurableMemorySlot<'a>),
}

impl<'a, O: mlircontext::Registry> DestructurableAllocationOpInterfaceVisitor<'a, O> for AllocCall<'_, '_, 'a, O> {
    type Out = Ret<'a>;

    fn visit<T: DestructurableAllocationOpInterface<'a, O>>(self) -> Ret<'a> {
        match self {
            AllocCall::Slots(ssa, op, layout) => Ret::Slots(T::get_destructurable_slots(ssa, op, layout)),
            AllocCall::Destructure(rw, op, slot, used, new) => Ret::Subslots(T::destructure(rw, op, slot, used, new)),
            AllocCall::Complete(rw, op, slot) => Ret::Op(T::handle_destructuring_complete(rw, op, slot)),
        }
    }
}

/// A call of a `DestructurableAccessorOpInterface` method
enum AccessorCall<'x, 'r, 'a, O> {
    CanRewire(&'x SSA<'a, O>, OpId, &'x DestructurableMemorySlot<'a>, &'x mut Vec<Attribute<'a>>, &'x mut Vec<MemorySlot<'a>>, &'x DataLayout),
    Rewire(&'x mut Rewriter<'r, 'a, O>, OpId, &'x DestructurableMemorySlot<'a>, &'x [(Attribute<'a>, MemorySlot<'a>)], &'x DataLayout),
}

impl<'a, O: mlircontext::Registry> DestructurableAccessorOpInterfaceVisitor<'a, O> for AccessorCall<'_, '_, 'a, O> {
    type Out = Ret<'a>;

    fn visit<T: DestructurableAccessorOpInterface<'a, O>>(self) -> Ret<'a> {
        match self {
            AccessorCall::CanRewire(ssa, op, slot, used, safe, layout) => Ret::Bool(T::can_rewire(ssa, op, slot, used, safe, layout)),
            AccessorCall::Rewire(rw, op, slot, subslots, layout) => Ret::Deletion(T::rewire(rw, op, slot, subslots, layout)),
        }
    }
}

/// A call of `SafeMemorySlotAccessOpInterface::ensure_only_safe_accesses`
struct SafeCall<'x, 'a, O>(&'x SSA<'a, O>, OpId, &'x MemorySlot<'a>, &'x mut Vec<MemorySlot<'a>>, &'x DataLayout);

impl<'a, O: mlircontext::Registry> SafeMemorySlotAccessOpInterfaceVisitor<'a, O> for SafeCall<'_, 'a, O> {
    type Out = bool;

    fn visit<T: SafeMemorySlotAccessOpInterface<'a, O>>(self) -> bool {
        let SafeCall(ssa, op, slot, safe, layout) = self;
        T::ensure_only_safe_accesses(ssa, op, slot, safe, layout)
    }
}

/// A call of a `PromotableOpInterface` method
enum OpCall<'x, 'r, 'a, O> {
    CanRemove(&'x SSA<'a, O>, OpId, &'x [Use], &'x mut Vec<Use>, &'x DataLayout),
    Remove(&'x mut Rewriter<'r, 'a, O>, OpId, &'x [Use]),
}

impl<'a, O: mlircontext::Registry> PromotableOpInterfaceVisitor<'a, O> for OpCall<'_, '_, 'a, O> {
    type Out = Ret<'a>;

    fn visit<T: PromotableOpInterface<'a, O>>(self) -> Ret<'a> {
        match self {
            OpCall::CanRemove(ssa, op, blocking, new, layout) => Ret::Bool(T::can_uses_be_removed(ssa, op, blocking, new, layout)),
            OpCall::Remove(rw, op, blocking) => Ret::Deletion(T::remove_blocking_uses(rw, op, blocking)),
        }
    }
}

fn slots<'a, O: SroaRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, layout: &DataLayout) -> Option<Vec<DestructurableMemorySlot<'a>>> {
    which_destructurable_allocation_op_interface(ssa, op).map(|w| visit_destructurable_allocation_op_interface(w, AllocCall::Slots(ssa, op, layout)).slots())
}

// ---- the IR around ----

/// The ops that allocate destructurable slots in `region`, those of nested regions first
/// (upstream's `region.walk`, in post-order)
fn collect_allocators<'a, O: SroaRegistry<'a>>(ssa: &SSA<'a, O>, region: RegionId, out: &mut Vec<OpId>) {
    for block in ssa.blocks(region) {
        for op in ssa.block_ops(*block) {
            for r in ssa.regions(op) {
                collect_allocators(ssa, *r, out);
            }
            if which_destructurable_allocation_op_interface(ssa, op).is_some() {
                out.push(op);
            }
        }
    }
}

/// `ops` in the order of the IR, each block after those dominating it (upstream
/// `topologicalSort`: an op after those it uses)
fn topological_sort<O: mlircontext::Registry>(ssa: &SSA<'_, O>, dom: &Dominance, ops: &[OpId]) -> Vec<OpId> {
    if ops.len() <= 1 {
        return ops.to_vec();
    }
    let mut top = ops[0];
    while let Some(p) = ssa.parent_op(top) {
        top = p;
    }
    let mut out = Vec::new();
    let mut stack = vec![top];
    while let Some(op) = stack.pop() {
        if ops.contains(&op) {
            out.push(op);
        }
        for r in ssa.regions(op).iter().rev() {
            for b in by_dominance(ssa, dom, *r).into_iter().rev() {
                stack.extend(ssa.block_ops(b).collect::<Vec<_>>().into_iter().rev());
            }
        }
    }
    out
}

/// The blocks of `region` in preorder of the dominator tree, and those it does not reach after
fn by_dominance<O: mlircontext::Registry>(ssa: &SSA<'_, O>, dom: &Dominance, region: RegionId) -> Vec<mlircontext::BlockId> {
    let blocks = ssa.blocks(region);
    let Some(&entry) = blocks.first() else { return Vec::new() };
    let mut out = Vec::new();
    let mut stack = vec![entry];
    while let Some(b) = stack.pop() {
        out.push(b);
        stack.extend(dom.children(region, b).into_iter().rev());
    }
    out.extend(blocks.iter().filter(|b| !out.contains(b)).copied().collect::<Vec<_>>());
    out
}

// ---- the analysis ----

/// What destructuring a slot takes (`MemorySlotDestructuringInfo`)
#[derive(Default)]
struct Info<'a> {
    /// The indices of the parts used
    used: Vec<Attribute<'a>>,
    /// The uses each op must give up, by op, in the order first met
    blocking: Vec<(OpId, Vec<Use>)>,
    /// The ops that access the slot, rewired to its parts
    accessors: Vec<OpId>,
}

impl Info<'_> {
    fn block(&mut self, u: Use) {
        match self.blocking.iter_mut().find(|(op, _)| *op == u.op) {
            Some((_, uses)) => {
                if let Err(i) = uses.binary_search_by_key(&u.index, |x| x.index) {
                    uses.insert(i, u);
                }
            }
            None => self.blocking.push((u.op, vec![u])),
        }
    }

    fn blocking_of(&self, op: OpId) -> Option<&[Use]> {
        self.blocking.iter().find(|(o, _)| *o == op).map(|(_, u)| u.as_slice())
    }
}

/// Whether and how `slot` can be destructured (`computeDestructuringInfo`)
fn analyze<'a, O: SroaRegistry<'a>>(ssa: &SSA<'a, O>, slot: &DestructurableMemorySlot<'a>, layout: &DataLayout) -> Option<Info<'a>> {
    let ptr = slot.slot.ptr;
    if ssa.uses(ptr).is_empty() {
        return None;
    }
    let mut info = Info::default();
    let mut must_be_safe = Vec::new();
    for u in ssa.uses(ptr).iter().rev().copied().collect::<Vec<_>>() {
        if let Some(w) = which_destructurable_accessor_op_interface(ssa, u.op)
            && visit_destructurable_accessor_op_interface(w, AccessorCall::CanRewire(ssa, u.op, slot, &mut info.used, &mut must_be_safe, layout)).bool()
        {
            info.accessors.push(u.op);
            continue;
        }
        info.block(u);
    }

    let mut visited = BTreeSet::new();
    while let Some(sub) = must_be_safe.pop() {
        for u in ssa.uses(sub.ptr).iter().rev().copied().collect::<Vec<_>>() {
            if !visited.insert((u.op, u.index)) {
                continue;
            }
            let safe = which_safe_memory_slot_access_op_interface(ssa, u.op).is_some_and(|w| visit_safe_memory_slot_access_op_interface(w, SafeCall(ssa, u.op, &sub, &mut must_be_safe, layout)));
            if !safe {
                info.block(u);
            }
        }
    }

    for user in forward_slice(ssa, ptr) {
        let Some(blocking) = info.blocking_of(user).map(<[Use]>::to_vec) else { continue };
        let w = which_promotable_op_interface(ssa, user)?;
        let mut new = Vec::new();
        if !visit_promotable_op_interface(w, OpCall::CanRemove(ssa, user, &blocking, &mut new, layout)).bool() {
            return None;
        }
        new.into_iter().for_each(|u| info.block(u));
    }
    Some(info)
}

// ---- the transformation ----

/// Destructures what it can of the slots of `work`, over and over while a slot is destructured
/// (`tryToDestructureMemorySlots`)
fn destructure_all<'a, O: SroaRegistry<'a>>(ssa: &mut SSA<'a, O>, dom: &Dominance, layout: &DataLayout, mut work: Vec<OpId>) -> bool {
    let mut any = false;
    loop {
        let mut next = Vec::with_capacity(work.len());
        let mut changed = false;
        for alloc in work {
            // a slot destructured may leave the allocator's other slots stale: one at a time
            let found = slots(ssa, alloc, layout).unwrap_or_default().into_iter().find_map(|slot| {
                let info = analyze(ssa, &slot, layout)?;
                Some((slot, info))
            });
            match found {
                Some((slot, info)) => {
                    destructure(ssa, dom, layout, alloc, &slot, &info, &mut next);
                    changed = true;
                }
                None => next.push(alloc),
            }
        }
        if !changed {
            return any;
        }
        any = true;
        work = next;
    }
}

/// Splits `slot` of `alloc` into its parts used, its users rewired or rid of their uses
/// (`destructureSlot`)
fn destructure<'a, O: SroaRegistry<'a>>(ssa: &mut SSA<'a, O>, dom: &Dominance, layout: &DataLayout, alloc: OpId, slot: &DestructurableMemorySlot<'a>, info: &Info<'a>, allocators: &mut Vec<OpId>) {
    let w = which_destructurable_allocation_op_interface(ssa, alloc).expect("an allocator");
    let block = match ssa.def(slot.slot.ptr) {
        mlircontext::Def::Result(op, _) => ssa.parent_block(op),
        mlircontext::Def::Arg(b, _) => Some(b),
        mlircontext::Def::Forward => None,
    }
    .expect("the slot's pointer is placed");
    let mut rw = Rewriter::new(ssa);
    rw.set_start(block);
    let subslots = visit_destructurable_allocation_op_interface(w, AllocCall::Destructure(&mut rw, alloc, slot, &info.used, allocators)).subslots();

    let mut users: Vec<OpId> = info.blocking.iter().map(|(op, _)| *op).collect();
    for a in &info.accessors {
        if !users.contains(a) {
            users.push(*a);
        }
    }
    let users = topological_sort(rw.ssa(), dom, &users);

    let mut erase = Vec::new();
    for op in users.into_iter().rev() {
        rw.set_after(op);
        let deletion = match which_destructurable_accessor_op_interface(rw.ssa(), op) {
            Some(a) => visit_destructurable_accessor_op_interface(a, AccessorCall::Rewire(&mut rw, op, slot, &subslots, layout)).deletion(),
            None => {
                let p = which_promotable_op_interface(rw.ssa(), op).expect("a blocking user is promotable");
                let blocking = info.blocking_of(op).expect("a blocking user").to_vec();
                visit_promotable_op_interface(p, OpCall::Remove(&mut rw, op, &blocking)).deletion()
            }
        };
        if deletion == Deletion::Delete {
            erase.push(op);
        }
    }
    for op in erase {
        rw.erase_op(op);
    }
    debug_assert!(rw.ssa().uses(slot.slot.ptr).is_empty(), "after destructuring, the original slot pointer should no longer be used");

    if let Some(new) = visit_destructurable_allocation_op_interface(w, AllocCall::Complete(&mut rw, alloc, slot)).op() {
        allocators.push(new);
    }
}
