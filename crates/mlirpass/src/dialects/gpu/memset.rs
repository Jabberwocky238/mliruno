//! `gpu.memset`: its fold (upstream `MemsetOp::fold`): memref casts of its operands

use mlircontext::{OpId, SSA};
use mlirformat::gpu::MemsetOp;

use super::_canonicalize::{fold_memref_cast, GpuRegistry};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: GpuRegistry<'a>> Fold<'a, O> for MemsetOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        fold_memref_cast(ssa, op)
    }
}
