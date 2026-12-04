//! `gpu.all_reduce`: its fold (upstream `AllReduceOp::fold`): uniform in a launch's entry block

use mlircontext::{OpId, SSA};
use mlirformat::gpu::AllReduceOp;

use super::_canonicalize::{in_launch_entry, mark_uniform, GpuRegistry};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: GpuRegistry<'a>> Fold<'a, O> for AllReduceOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        let in_entry = in_launch_entry(ssa, op);
        ssa.get_mut::<AllReduceOp<'a>>(op).map_or(FoldResult::Failed, |r| mark_uniform(in_entry, &mut r.uniform))
    }
}
