//! `affine.for`: its fold (upstream `AffineOps.cpp`)

use mlircontext::{OpId, SSA};
use mlirformat::affine;

use super::_canonicalize::*;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: AffineRegistry<'a>> Fold<'a, O> for affine::For<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        fold_for(ssa, op)
    }
}
