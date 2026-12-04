//! `arith.subi`: its fold (upstream `SubIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::SubI;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<SubI<'a>>> Fold<'a, O> for SubI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Subi)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::SubI, benefit = 2, name = "SubIRHSAddConstant")]
    fn sub_irhs_add_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::AddI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Sub01, merge_flags: false, new: IntBin::AddI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubILHSAddConstant")]
    fn sub_ilhs_add_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::AddI>(v), inner_const_first: false, const_on_lhs: true, fold: ConstFold::Sub10, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubIRHSSubConstantRHS")]
    fn sub_irhs_sub_constant_rhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Add, merge_flags: true, new: IntBin::SubI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubIRHSSubConstantLHS")]
    fn sub_irhs_sub_constant_lhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: true, const_on_lhs: false, fold: ConstFold::Sub01, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubILHSSubConstantRHS")]
    fn sub_ilhs_sub_constant_rhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: false, const_on_lhs: true, fold: ConstFold::Add, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubILHSSubConstantLHS")]
    fn sub_ilhs_sub_constant_lhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: true, const_on_lhs: true, fold: ConstFold::Sub10, merge_flags: true, new: IntBin::AddI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubISubILHSRHSLHS")]
    fn sub_i_sub_ilhsrhslhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        let b = &*rw.body;
        let (s, x2) = b.operands2(op);
        let Some(sub) = b.def_of::<arith::SubI>(s) else { return false };
        let (x, y) = b.operands2(sub);
        if x != x2 {
            return false;
        }
        let ty = b[y].ty.clone();
        let Some(zero) = Folder::zero_attr(&ty) else { return false };
        let flags = overflow_attr(overflow(b[sub].get("overflowFlags").as_ref()) & overflow(b[op].get("overflowFlags").as_ref()));
        rw.fuse_locs(&[op, sub]);
        rw.set_before(op);
        let c = rw.constant(zero, ty);
        {
            let t = rw.body.result_ty(op);
            rw.replace_by(op, arith::SubI { lhs: c, rhs: y, overflow_flags: Some(flags), result: t, ..Default::default() });
            true
        }
    }
