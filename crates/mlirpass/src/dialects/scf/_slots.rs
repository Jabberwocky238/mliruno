//! The scf dialect's ops of `PromotableRegionOpInterface` (upstream `SCF/IR/MemorySlot.cpp`): a
//! slot promoted through `scf.execute_region`, `scf.if`, `scf.index_switch`, `scf.for` and
//! `scf.while` (its value passed along as one more result, iteration argument and yielded value
//! where its regions store to it), `scf.forall`, `scf.parallel` and `scf.reduce` (only where they
//! do not: their bodies may run in parallel).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use mlircontext::{BlockId, Def, OpId, RegionId, ValueId, SSA};
use mlirformat::{scf, MemorySlot};

use super::_canonicalize::{yield_at_end, ScfRegistry};
use crate::interfaces::PromotableRegionOpInterface;
use crate::rewrite::Rewriter;

/// The slot's value at the end of `block`, `default` where its regions set none there
fn at_end_of(block: BlockId, default: ValueId, at_end: &BTreeMap<BlockId, Option<ValueId>>) -> ValueId {
    at_end.get(&block).copied().flatten().unwrap_or(default)
}

/// The slot's value at the end of `block` passed by its terminator as one more operand
/// (`memoryslot::updateTerminator`)
fn update_terminator<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, block: BlockId, default: ValueId, at_end: &BTreeMap<BlockId, Option<ValueId>>) {
    let Some(term) = rw.ssa().last_op(block) else { return };
    let v = at_end_of(block, default, at_end);
    rw.append_operand(term, v);
}

/// The last block of region `r`
fn last_block<O: mlircontext::Registry>(ssa: &SSA<'_, O>, r: RegionId) -> Option<BlockId> {
    ssa.blocks(r).last().copied()
}

/// The op made again with the slot's value as one more result: that result
fn with_result<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>) -> ValueId {
    let made = rw.replace_with_new_results(op, slot.elem.clone());
    *rw.ssa().results(made).last().expect("the result added")
}

/// The location of the slot's pointer
fn slot_loc<'a, O: mlircontext::Registry>(ssa: &SSA<'a, O>, slot: &MemorySlot<'a>) -> Option<mlircontext::Str<'a>> {
    match ssa.def(slot.ptr) {
        Def::Result(op, _) => ssa.loc(op).cloned(),
        _ => None,
    }
}

// ---- scf.execute_region ----

impl<'a, O: ScfRegistry<'a>> PromotableRegionOpInterface<'a, O> for scf::ExecuteRegion<'a> {
    fn is_region_promotable(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        alloc::vec![(rw.ssa().region(op, 0), reaching)]
    }

    /// Each block ending in `scf.yield` yields the slot's value too
    fn finalize_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId, stores: bool, at_end: &BTreeMap<BlockId, Option<ValueId>>) -> ValueId {
        if !stores {
            return reaching;
        }
        let region = rw.ssa().region(op, 0);
        for b in rw.ssa().blocks(region).to_vec() {
            if rw.ssa().last_op(b).is_some_and(|t| rw.ssa().is::<scf::YieldOp<'a>>(t)) {
                update_terminator(rw, b, reaching, at_end);
            }
        }
        with_result(rw, op, slot)
    }
}

// ---- scf.for ----

impl<'a, O: ScfRegistry<'a>> PromotableRegionOpInterface<'a, O> for scf::For<'a> {
    fn is_region_promotable(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>, _: RegionId, _: bool) -> bool {
        true
    }

    /// Where the body stores: the slot's value one more iteration argument
    fn setup_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId, stores: bool) -> Vec<(RegionId, ValueId)> {
        let body = rw.ssa().region(op, 0);
        if !stores {
            return alloc::vec![(body, reaching)];
        }
        rw.append_operand(op, reaching);
        let entry = rw.ssa().blocks(body)[0];
        let loc = slot_loc(rw.ssa(), slot);
        let arg = rw.add_arg(entry, slot.elem.clone(), loc);
        alloc::vec![(body, arg)]
    }

    fn finalize_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId, stores: bool, at_end: &BTreeMap<BlockId, Option<ValueId>>) -> ValueId {
        if !stores {
            return reaching;
        }
        if let Some(b) = last_block(rw.ssa(), rw.ssa().region(op, 0)) {
            update_terminator(rw, b, reaching, at_end);
        }
        with_result(rw, op, slot)
    }
}

// ---- scf.if ----

impl<'a, O: ScfRegistry<'a>> PromotableRegionOpInterface<'a, O> for scf::If<'a> {
    fn is_region_promotable(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        alloc::vec![(rw.ssa().region(op, 0), reaching), (rw.ssa().region(op, 1), reaching)]
    }

    /// Both branches yield the slot's value: an else branch made where there is none
    fn finalize_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId, stores: bool, at_end: &BTreeMap<BlockId, Option<ValueId>>) -> ValueId {
        if !stores {
            return reaching;
        }
        let (then_r, else_r) = (rw.ssa().region(op, 0), rw.ssa().region(op, 1));
        if let Some(b) = last_block(rw.ssa(), then_r) {
            update_terminator(rw, b, reaching, at_end);
        }
        if rw.ssa().blocks(else_r).len() == 1 {
            let b = rw.ssa().blocks(else_r)[0];
            update_terminator(rw, b, reaching, at_end);
        } else {
            let ip = rw.insertion();
            let b = rw.create_block(else_r, &[]);
            yield_at_end(rw, b, &[reaching]);
            if let Some(ip) = ip {
                rw.set_insertion(ip);
            }
        }
        with_result(rw, op, slot)
    }
}

// ---- scf.index_switch ----

impl<'a, O: ScfRegistry<'a>> PromotableRegionOpInterface<'a, O> for scf::IndexSwitch<'a> {
    fn is_region_promotable(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        rw.ssa().regions(op).iter().map(|r| (*r, reaching)).collect()
    }

    /// Every case (the default first) yields the slot's value
    fn finalize_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId, stores: bool, at_end: &BTreeMap<BlockId, Option<ValueId>>) -> ValueId {
        if !stores {
            return reaching;
        }
        for r in rw.ssa().regions(op).to_vec() {
            if let Some(b) = last_block(rw.ssa(), r) {
                update_terminator(rw, b, reaching, at_end);
            }
        }
        with_result(rw, op, slot)
    }
}

// ---- scf.while ----

impl<'a, O: ScfRegistry<'a>> PromotableRegionOpInterface<'a, O> for scf::While<'a> {
    fn is_region_promotable(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>, _: RegionId, _: bool) -> bool {
        true
    }

    /// Where its regions store: the slot's value one more init, and an argument of each region
    fn setup_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId, stores: bool) -> Vec<(RegionId, ValueId)> {
        let (before, after) = (rw.ssa().region(op, 0), rw.ssa().region(op, 1));
        if !stores {
            return alloc::vec![(before, reaching), (after, reaching)];
        }
        rw.append_operand(op, reaching);
        let loc = slot_loc(rw.ssa(), slot);
        let b0 = rw.ssa().blocks(before)[0];
        let a0 = rw.ssa().blocks(after)[0];
        let before_arg = rw.add_arg(b0, slot.elem.clone(), loc.clone());
        let after_arg = rw.add_arg(a0, slot.elem.clone(), loc);
        alloc::vec![(before, before_arg), (after, after_arg)]
    }

    /// `scf.condition` and `scf.yield` pass the slot's value on, each region's argument the value
    /// where it sets none
    fn finalize_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId, stores: bool, at_end: &BTreeMap<BlockId, Option<ValueId>>) -> ValueId {
        if !stores {
            return reaching;
        }
        for r in [rw.ssa().region(op, 0), rw.ssa().region(op, 1)] {
            let entry = rw.ssa().blocks(r)[0];
            let arg = *rw.ssa().args(entry).last().expect("the argument added");
            if let Some(b) = last_block(rw.ssa(), r) {
                update_terminator(rw, b, arg, at_end);
            }
        }
        with_result(rw, op, slot)
    }
}

// ---- the parallel ones: only loads ----

impl<'a, O: ScfRegistry<'a>> PromotableRegionOpInterface<'a, O> for scf::ForallOp<'a> {
    /// Its body may run in parallel: no value passed from one run to the next
    fn is_region_promotable(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>, _: RegionId, stores: bool) -> bool {
        !stores
    }

    fn setup_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        alloc::vec![(rw.ssa().region(op, 0), reaching)]
    }

    fn finalize_promotion(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &MemorySlot<'a>, reaching: ValueId, _: bool, _: &BTreeMap<BlockId, Option<ValueId>>) -> ValueId {
        reaching
    }
}

impl<'a, O: ScfRegistry<'a>> PromotableRegionOpInterface<'a, O> for scf::ParallelOp<'a> {
    /// Its body may run in parallel: no value passed from one run to the next
    fn is_region_promotable(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>, _: RegionId, stores: bool) -> bool {
        !stores
    }

    fn setup_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        alloc::vec![(rw.ssa().region(op, 0), reaching)]
    }

    fn finalize_promotion(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &MemorySlot<'a>, reaching: ValueId, _: bool, _: &BTreeMap<BlockId, Option<ValueId>>) -> ValueId {
        reaching
    }
}

impl<'a, O: ScfRegistry<'a>> PromotableRegionOpInterface<'a, O> for scf::ReduceOp<'a> {
    /// Its reductions may run in parallel: no value passed from one to the next
    fn is_region_promotable(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>, _: RegionId, stores: bool) -> bool {
        !stores
    }

    fn setup_promotion(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        rw.ssa().regions(op).iter().map(|r| (*r, reaching)).collect()
    }

    fn finalize_promotion(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &MemorySlot<'a>, reaching: ValueId, _: bool, _: &BTreeMap<BlockId, Option<ValueId>>) -> ValueId {
        reaching
    }
}
