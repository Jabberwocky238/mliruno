//! `promote-buffers-to-stack` (upstream `BufferOptimizations.cpp`'s `PromoteBuffersToStack`): a
//! small `memref.alloc` never freed, whose aliases stay inside an automatic allocation scope, made
//! a `memref.alloca`
//!
//! Options: `max-alloc-size-in-bytes` (1024), `max-rank-of-allocated-memref` (1).

use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use mlircontext::{Contains, Error, FloatKind, OpId, RegionId, ShapedKind, Type, ValueId, SSA};
use mlirformat::memref;
use moremath::Executor;

use super::_view_flow::{find_dealloc, heap_allocations, is_loop, known_control_flow, region_of, ViewFlow, ViewFlowRegistry};
use crate::analysis::DataLayout;
use crate::pass::{Options, Pass};

/// The ops the pass looks at or makes
pub(crate) trait PromoteRegistry<'a>: ViewFlowRegistry<'a> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::RankOp<'a>> {}

impl<'a, O> PromoteRegistry<'a> for O where O: ViewFlowRegistry<'a> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::RankOp<'a>> {}

/// Whether an alias of the buffer leaves `region` through one of its region branch terminators
fn leaves_scope<'a, O: PromoteRegistry<'a>>(ssa: &SSA<'a, O>, region: RegionId, aliases: &BTreeSet<ValueId>) -> bool {
    aliases.iter().any(|a| ssa.uses(*a).iter().any(|u| mlirformat::is_region_branch_terminator(ssa, u.op) && region_of(ssa, u.op) == Some(region)))
}

/// `BufferPlacementAllocs`' `hasAllocationScope`: an automatic allocation scope around the
/// allocation, through known control flow and no loop, that none of its aliases leave
fn has_allocation_scope<'a, O: PromoteRegistry<'a>>(ssa: &SSA<'a, O>, alloc: ValueId, aliases: &BTreeSet<ValueId>) -> bool {
    let Some(def) = ssa.defining_op(alloc) else { return false };
    let mut region = region_of(ssa, def);
    while let Some(r) = region {
        let Some(parent) = ssa.region_parent(r) else { break };
        if ssa.spec(parent).traits.set.automatic_allocation_scope && !leaves_scope(ssa, r, aliases) {
            return true;
        }
        if is_loop(ssa, parent) || !known_control_flow(ssa, parent) {
            break;
        }
        region = region_of(ssa, parent);
    }
    false
}

fn element_bits(t: &Type<'_>, index: u64) -> Option<u64> {
    match t {
        Type::Index => Some(index),
        Type::Integer { width, .. } => Some(u64::from(*width)),
        Type::Float(k) => Some(match k {
            FloatKind::F16 | FloatKind::BF16 => 16,
            FloatKind::F32 | FloatKind::TF32 => 32,
            FloatKind::F64 => 64,
            FloatKind::F80 => 80,
            FloatKind::F128 => 128,
            _ => 8,
        }),
        Type::Complex(e) => element_bits(e, index).map(|b| 2 * b),
        Type::Shaped(s) if s.kind == ShapedKind::Vector => Some(t.element_count()? as u64 * element_bits(&s.elem, index)?),
        _ => None,
    }
}

/// `isSmallAlloc`: a static allocation of at most `max_bytes`, or a dynamic one of rank at most
/// `max_rank` sized by `memref.rank`s
fn is_small_alloc<'a, O: PromoteRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId, max_bytes: u64, max_rank: usize) -> bool {
    let Some(def) = ssa.defining_op(v).filter(|d| ssa.get::<memref::AllocOp<'a>>(*d).is_some()) else { return false };
    let t = ssa.value_type(v);
    let Type::Shaped(s) = t else { return false };
    let Some(dims) = &s.shape else { return false };
    match t.element_count() {
        Some(n) => element_bits(&s.elem, u64::from(DataLayout::index_bitwidth(ssa, def))).is_some_and(|bits| n as u64 * bits <= max_bytes * 8),
        None => dims.len() <= max_rank && ssa.operands(def).iter().all(|o| ssa.defining_op(*o).is_some_and(|d| ssa.get::<memref::RankOp<'a>>(d).is_some())),
    }
}

/// `promote-buffers-to-stack`, on a `func.func`
pub struct PromoteBuffersToStack;

impl<'a, O: PromoteRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for PromoteBuffersToStack {
    const NAME: &'static str = "promote-buffers-to-stack";
    const ANCHOR: Option<&'static str> = Some("func.func");
    const OPTIONS: &'static [&'static str] = &["max-alloc-size-in-bytes", "max-rank-of-allocated-memref"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let max_bytes: u64 = options.value("max-alloc-size-in-bytes", 1024)?;
        let max_rank: usize = options.value("max-rank-of-allocated-memref", 1)?;
        let flow = ViewFlow::new(ssa, op);
        let mut allocs = Vec::new();
        for o in ssa.preorder(op) {
            let [v] = heap_allocations(ssa, o)[..] else { continue };
            if let Some(dealloc) = find_dealloc(ssa, v) {
                allocs.push((v, dealloc));
            }
        }
        for (v, dealloc) in allocs {
            if dealloc.is_some() || !is_small_alloc(ssa, v, max_bytes, max_rank) || !has_allocation_scope(ssa, v, &flow.resolve(v)) {
                continue;
            }
            let Some(alloc) = ssa.defining_op(v) else { continue };
            let Some(a) = ssa.get::<memref::AllocOp<'a>>(alloc) else { continue };
            let alignment = a.alignment.clone();
            let p = memref::AllocOp::parts(ssa, alloc);
            let attrs = ssa.attrs(alloc).to_vec();
            let loc = ssa.loc(alloc).cloned();
            let parts = memref::AllocaOpParts { dynamic_sizes: p.dynamic_sizes, symbol_operands: p.symbol_operands, dynamic_sizes_ty: p.dynamic_sizes_ty, symbol_operands_ty: p.symbol_operands_ty, memref: p.memref };
            let new = ssa.create(memref::AllocaOp { alignment }, memref::AllocaOp::state(parts, attrs, loc));
            ssa.insert(new, mlircontext::At::Before(alloc));
            let r = ssa.result(new, 0);
            ssa.replace_all_uses(v, r);
            ssa.erase(alloc);
        }
        Ok(())
    }
}
