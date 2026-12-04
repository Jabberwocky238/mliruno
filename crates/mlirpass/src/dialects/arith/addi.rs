//! `arith.addi`: its fold (upstream `AddIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::AddI;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<AddI<'a>>> Fold<'a, O> for AddI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Addi)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::AddI, benefit = 2)]
    fn add_i_add_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::AddI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Add, merge_flags: true, new: IntBin::AddI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::AddI, benefit = 2, name = "AddISubConstantRHS")]
    fn add_i_sub_constant_rhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Sub10, merge_flags: true, new: IntBin::AddI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::AddI, benefit = 2, name = "AddISubConstantLHS")]
    fn add_i_sub_constant_lhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: true, const_on_lhs: false, fold: ConstFold::Add, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite(rw, op)
    }

    #[rewrite(arith::AddI, benefit = 2)]
    fn add_i_mul_negative_one_rhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddI<'a>) -> bool {
        let b = &*rw.body;
        let (x, m) = b.operands2(op);
        let Some(mul) = b.def_of::<arith::MulI>(m) else { return false };
        let (y, c) = b.operands2(mul);
        if !b.splat_int(c).is_some_and(ApInt::is_all_ones) {
            return false;
        }
        let mut locs = vec![op];
        locs.extend(rw.body.def_op(c));
        rw.fuse_locs(&locs);
        { rw.replace_by(op, arith::SubI { lhs: x, rhs: y, result: rw.body.result_ty(op), ..Default::default() }); true }
    }

    #[rewrite(arith::AddI, benefit = 2)]
    fn add_i_mul_negative_one_lhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddI<'a>) -> bool {
        let b = &*rw.body;
        let (m, y) = b.operands2(op);
        let Some(mul) = b.def_of::<arith::MulI>(m) else { return false };
        let (x, c) = b.operands2(mul);
        if !b.splat_int(c).is_some_and(ApInt::is_all_ones) {
            return false;
        }
        let mut locs = vec![op];
        locs.extend(rw.body.def_op(c));
        rw.fuse_locs(&locs);
        { rw.replace_by(op, arith::SubI { lhs: y, rhs: x, result: rw.body.result_ty(op), ..Default::default() }); true }
    }
