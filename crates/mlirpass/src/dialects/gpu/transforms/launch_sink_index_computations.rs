//! `gpu-launch-sink-index-computations` (upstream `GpuLaunchSinkIndexComputationsPass`,
//! GPU/Transforms/KernelOutlining.cpp's `sinkOperationsIntoLaunchOp`): the constants and index
//! computations (`memref.dim`, `arith.select`, `arith.cmpi`) a `gpu.launch` body uses from above
//! are cloned into its entry block, the body's uses taking the clones

use alloc::vec::Vec;
use mlircontext::{At, Contains, Def, Mapping, OpId, RegionId, ValueId, SSA};
use mlirformat::{arith, gpu, memref};
use moremath::Executor;

use crate::pass::{Options, Pass};

/// The ops the pass looks at
pub(crate) trait SinkRegistry<'a>: mlirformat::Registry<'a> + Contains<gpu::LaunchOp<'a>> + Contains<memref::DimOp<'a>> + Contains<arith::Select<'a>> + Contains<arith::CmpI<'a>> {}

impl<'a, O> SinkRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<gpu::LaunchOp<'a>> + Contains<memref::DimOp<'a>> + Contains<arith::Select<'a>> + Contains<arith::CmpI<'a>> {}

/// Whether region `r` is `of` or inside it
fn region_within<'a, O: SinkRegistry<'a>>(ssa: &SSA<'a, O>, mut r: RegionId, of: RegionId) -> bool {
    loop {
        if r == of {
            return true;
        }
        match ssa.region_parent(r).and_then(|o| ssa.parent_block(o)).and_then(|b| ssa.block_parent(b)) {
            Some(up) => r = up,
            None => return false,
        }
    }
}

fn op_within<'a, O: SinkRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, region: RegionId) -> bool {
    ssa.parent_block(op).and_then(|b| ssa.block_parent(b)).is_some_and(|r| region_within(ssa, r, region))
}

fn value_within<'a, O: SinkRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId, region: RegionId) -> bool {
    match ssa.def(v) {
        Def::Result(o, _) => op_within(ssa, o, region),
        Def::Arg(b, _) => ssa.block_parent(b).is_some_and(|r| region_within(ssa, r, region)),
        Def::Forward => false,
    }
}

/// The values the ops in `region` use from above it (upstream `getUsedValuesDefinedAbove`)
fn used_values_defined_above<'a, O: SinkRegistry<'a>>(ssa: &SSA<'a, O>, region: RegionId) -> Vec<ValueId> {
    let mut out = Vec::new();
    for b in ssa.blocks(region) {
        for o in ssa.block_ops(*b) {
            for op in ssa.preorder(o) {
                for v in ssa.operands(op) {
                    if !value_within(ssa, *v, region) && !out.contains(v) {
                        out.push(*v);
                    }
                }
            }
        }
    }
    out
}

fn index_computation<'a, O: SinkRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    ssa.spec(op).traits.set.constant_like || ssa.get::<memref::DimOp<'a>>(op).is_some() || ssa.get::<arith::Select<'a>>(op).is_some() || ssa.get::<arith::CmpI<'a>>(op).is_some()
}

/// Whether `op` can be sunk (its operands available inside or among `deps`), adding it and
/// what it needs to `sunk` (upstream `extractBeneficiaryOps`)
fn beneficiary<'a, O: SinkRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, deps: &[ValueId], sunk: &mut Vec<OpId>, available: &mut Vec<ValueId>) -> bool {
    if sunk.contains(&op) {
        return true;
    }
    if !index_computation(ssa, op) {
        return false;
    }
    for v in ssa.operands(op) {
        if available.contains(v) {
            continue;
        }
        let ok = ssa.defining_op(*v).is_some_and(|d| beneficiary(ssa, d, deps, sunk, available));
        if !ok && !deps.contains(v) {
            return false;
        }
    }
    sunk.push(op);
    available.extend(ssa.results(op).iter().copied());
    true
}

fn sink_into_launch<'a, O: SinkRegistry<'a>>(ssa: &mut SSA<'a, O>, launch: OpId) {
    let Some(&region) = ssa.regions(launch).first() else { return };
    let Some(&entry) = ssa.blocks(region).first() else { return };
    let candidates = used_values_defined_above(ssa, region);
    let (mut sunk, mut available) = (Vec::new(), Vec::new());
    for v in &candidates {
        if let Some(d) = ssa.defining_op(*v) {
            beneficiary(ssa, d, &candidates, &mut sunk, &mut available);
        }
    }
    let first = ssa.first_op(entry);
    let mut map = Mapping::default();
    for op in sunk {
        let c = ssa.clone_op(op, &mut map);
        ssa.insert(c, first.map_or(At::End(entry), At::Before));
        let pairs: Vec<(ValueId, ValueId)> = ssa.results(op).iter().copied().zip(ssa.results(c).iter().copied()).collect();
        for (from, to) in pairs {
            let uses: Vec<_> = ssa.uses(from).to_vec();
            for u in uses {
                if op_within(ssa, u.op, region) {
                    ssa.set_operand(u.op, u.index as usize, to);
                }
            }
        }
    }
}

/// `gpu-launch-sink-index-computations`, on any op
pub struct GpuLaunchSinkIndexComputations;

impl<'a, O: SinkRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for GpuLaunchSinkIndexComputations {
    const NAME: &'static str = "gpu-launch-sink-index-computations";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let launches: Vec<OpId> = ssa.postorder(op).into_iter().filter(|o| ssa.get::<gpu::LaunchOp<'a>>(*o).is_some()).collect();
        for l in launches {
            sink_into_launch(ssa, l);
        }
        Ok(())
    }
}
