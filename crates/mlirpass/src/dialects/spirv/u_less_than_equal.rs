//! the spirv op of `u_less_than_equal.rs` in mlirformat: its fold (upstream `ULessThanEqualOp::fold`, in `_canonicalize.rs` with the other spirv ops')

use mlircontext::{OpId, SSA};
use mlirformat::spirv;

use super::_canonicalize::*;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: SpirvRegistry<'a>> Fold<'a, O> for spirv::ULessThanEqualOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(SpirvFold::ULessThanEqual)
    }
}
