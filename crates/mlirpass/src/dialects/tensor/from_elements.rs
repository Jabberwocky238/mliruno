//! `tensor.from_elements`: its fold (upstream `TensorOps.cpp`)

use mlircontext::{OpId, SSA};
use mlirformat::tensor;

use super::_canonicalize::*;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: TensorRegistry<'a>> Fold<'a, O> for tensor::FromElementsOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(TensorFold::FromElements)
    }
}
