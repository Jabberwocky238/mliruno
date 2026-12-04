use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use mlirformat::scf_hand;

use super::memslot::{Promotable};
use mlirformat::interfaces::types::{MemorySlot};
use crate::{BlockId, Body, OpId, RegionId, Rewriter, ValueId};
use mlirformat::scf;

pub struct ScfSlots;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RegionOp {
    ExecuteRegion,
    For,
    Forall,
    If,
    IndexSwitch,
    Parallel,
    Reduce,
    While,
}

impl RegionOp {
    fn of(b: &Body<'_>, op: OpId) -> Option<Self> {
        let d = &b[op];
        if d.is::<scf_hand::ExecuteRegion>() {
            Some(RegionOp::ExecuteRegion)
        } else if d.is::<scf_hand::For>() {
            Some(RegionOp::For)
        } else if d.is::<scf::ForallOp>() {
            Some(RegionOp::Forall)
        } else if d.is::<scf_hand::If>() {
            Some(RegionOp::If)
        } else if d.is::<scf_hand::IndexSwitch>() {
            Some(RegionOp::IndexSwitch)
        } else if d.is::<scf::ParallelOp>() {
            Some(RegionOp::Parallel)
        } else if d.is::<scf::ReduceOp>() {
            Some(RegionOp::Reduce)
        } else if d.is::<scf_hand::While>() {
            Some(RegionOp::While)
        } else {
            None
        }
    }

    fn parallel(self) -> bool {
        matches!(self, RegionOp::Forall | RegionOp::Parallel | RegionOp::Reduce)
    }
}

impl ScfSlots {
    fn update_terminator(b: &mut Body<'_>, block: BlockId, default: ValueId, at_end: &BTreeMap<BlockId, Option<ValueId>>) {
        let v = at_end.get(&block).copied().flatten().unwrap_or(default);
        let t = b.last_op(block).expect("a terminator");
        let mut ops = b[t].operands().to_vec();
        ops.push(v);
        b.set_operands(t, ops);
    }

    fn add_arg<'a>(b: &mut Body<'a>, region: RegionId, slot: &MemorySlot<'a>) -> ValueId {
        let entry = b[region].blocks[0];
        let arg = b.add_arg(entry, slot.elem.clone());
        b[arg].loc = b[slot.ptr].loc.clone();
        arg
    }
}

impl Promotable for ScfSlots {
    fn dialect(&self) -> &str {
        "scf"
    }

    fn is_region_op(&self, b: &Body<'_>, op: OpId) -> bool {
        RegionOp::of(b, op).is_some()
    }

    fn region_promotable<'a>(&self, b: &Body<'a>, op: OpId, _: &MemorySlot<'a>, _: RegionId, stores: bool) -> Option<bool> {
        let k = RegionOp::of(b, op)?;
        Some(!(k.parallel() && stores))
    }

    fn setup_promotion<'a>(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId, stores: bool) -> Vec<(RegionId, ValueId)> {
        let Some(k) = RegionOp::of(rw.body, op) else { return Vec::new() };
        let regions = rw.body[op].regions().to_vec();
        match k {
            // The init operand goes in with its result, in `finalize_promotion`
            RegionOp::For | RegionOp::While if stores => {
                regions.iter().map(|r| (*r, Self::add_arg(rw.body, *r, slot))).collect()
            }
            _ => regions.iter().map(|r| (*r, reaching)).collect(),
        }
    }

    fn finalize_promotion<'a>(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId, stores: bool, at_end: &BTreeMap<BlockId, Option<ValueId>>) -> ValueId {
        let Some(k) = RegionOp::of(rw.body, op) else { return reaching };
        if !stores || k.parallel() {
            return reaching;
        }
        let regions = rw.body[op].regions().to_vec();
        match k {
            RegionOp::ExecuteRegion => {
                for block in rw.body[regions[0]].blocks.clone() {
                    if rw.body.last_op(block).is_some_and(|t| rw.body[t].is::<scf::YieldOp>()) {
                        Self::update_terminator(rw.body, block, reaching, at_end);
                    }
                }
            }
            RegionOp::For | RegionOp::IndexSwitch => {
                for r in &regions {
                    let last = *rw.body[*r].blocks.last().expect("a block");
                    Self::update_terminator(rw.body, last, reaching, at_end);
                }
            }
            RegionOp::If => {
                let then = *rw.body[regions[0]].blocks.last().expect("a then block");
                Self::update_terminator(rw.body, then, reaching, at_end);
                if rw.body[regions[1]].blocks.len() == 1 {
                    let last = rw.body[regions[1]].blocks[0];
                    Self::update_terminator(rw.body, last, reaching, at_end);
                } else {
                    let ip = rw.ip;
                    let block = rw.body.add_block(regions[1], &[]);
                    rw.set_start(block);
                    let loc = rw.body[op].loc();
                    let rt = rw.body[reaching].ty.clone();
                    let y = rw.emit(mlirformat::scf::YieldOp { results: alloc::vec![reaching], results_ty: alloc::vec![rt], ..Default::default() });
                    rw.body[y].set_loc(loc);
                    rw.ip = ip;
                }
            }
            RegionOp::While => {
                for r in &regions {
                    let entry = rw.body[*r].blocks[0];
                    let arg = *rw.body[entry].args.last().expect("the slot argument");
                    let last = *rw.body[*r].blocks.last().expect("a block");
                    Self::update_terminator(rw.body, last, arg, at_end);
                }
            }
            RegionOp::Forall | RegionOp::Parallel | RegionOp::Reduce => return reaching,
        }
        let init: &[ValueId] = if matches!(k, RegionOp::For | RegionOp::While) { core::slice::from_ref(&reaching) } else { &[] };
        let new = rw.with_extra(op, init, core::slice::from_ref(&slot.elem));
        *rw.body[new].results.last().expect("the added result")
    }
}
