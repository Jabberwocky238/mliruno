//! `linalg.softmax`: its fold (upstream `LinalgOps.cpp`)

use mlircontext::{OpId, SSA};
use mlirformat::linalg;

use super::_canonicalize::*;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: LinalgRegistry<'a>> Fold<'a, O> for linalg::SoftmaxOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(LinalgFold::Structured)
    }
}
