//! `memref.transpose`: its fold (upstream `MemRefOps.cpp`)

use mlircontext::{OpId, SSA};
use mlirformat::memref;

use super::_canonicalize::*;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: MemrefRegistry<'a>> Fold<'a, O> for memref::TransposeOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op }.fold(MemrefFold::Transpose)
    }
}
