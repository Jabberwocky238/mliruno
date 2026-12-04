//! `gpu.subgroup_reduce`: its fold (upstream `SubgroupReduceOp::fold`): of clusters of one lane, its
//! value; uniform in a launch's entry block

use mlircontext::{Const, OpId, SSA};
use mlirformat::gpu::SubgroupReduceOp;

use super::_canonicalize::{in_launch_entry, mark_uniform, GpuRegistry};
use crate::rewrite::{Fold, FoldResult, Folded, Operands};

impl<'a, O: GpuRegistry<'a>> Fold<'a, O> for SubgroupReduceOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        let in_entry = in_launch_entry(ssa, op);
        let value = SubgroupReduceOp::value(ssa, op);
        let Some(r) = ssa.get_mut::<SubgroupReduceOp<'a>>(op) else { return FoldResult::Failed };
        if r.cluster_size.as_ref().and_then(|a| Const::try_from(a).ok()?.as_int()).is_some_and(|i| i.signed() == 1) {
            return Folded::Value(value).into();
        }
        mark_uniform(in_entry, &mut r.uniform)
    }
}
