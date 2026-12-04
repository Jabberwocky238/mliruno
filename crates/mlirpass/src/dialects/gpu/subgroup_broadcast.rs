//! `gpu.subgroup_broadcast`: its fold (upstream `SubgroupBroadcastOp::fold`): a broadcast of a
//! broadcast is the inner one

use mlircontext::{OpId, SSA};
use mlirformat::gpu::SubgroupBroadcastOp;

use super::_canonicalize::{def_of, GpuRegistry};
use crate::rewrite::{Fold, FoldResult, Folded, Operands};

impl<'a, O: GpuRegistry<'a>> Fold<'a, O> for SubgroupBroadcastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        match def_of::<O, SubgroupBroadcastOp<'a>>(ssa, SubgroupBroadcastOp::src(ssa, op)) {
            Some(prev) => Folded::Value(ssa.result(prev, 0)).into(),
            None => FoldResult::Failed,
        }
    }
}
