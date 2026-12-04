//! `arith.mulsi_extended`: its fold (upstream `MulSIExtendedOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::MulSIExtended;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<MulSIExtended<'a>>> Fold<'a, O> for MulSIExtended<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::MulsiExtended)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::MulSIExtended, name = "MulSIExtendedToMulI")]
    fn mul_si_extended_to_mul_i<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::MulSIExtended<'a>) -> bool {
        extended_to_plain(rw, op, IntBin::MulI)
    }

    #[rewrite(arith::MulSIExtended, name = "MulSIExtendedRHSOne")]
    fn mul_si_extended_rhs_one<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::MulSIExtended<'a>) -> bool {
        let b = &*rw.body;
        let (x, c) = b.operands2(op);
        if !b.splat_int(c).is_some_and(|v| v.is_one() && !v.is_negative() && v.width > 1) {
            return false;
        }
        let ty = b[x].ty.clone();
        let Some(zero) = Folder::zero_attr(&ty) else { return false };
        let i1 = ty.with_element(Type::I1);
        rw.set_before(op);
        let z = rw.constant(zero, ty.clone());
        let cmp = rw.put(arith::CmpI { predicate: arith::CmpIPredicate::try_from(SLT).expect("case"), lhs: x, rhs: z, ty: ty.clone(), result: i1.clone(), ..Default::default() });
        let ext = rw.put(arith::ExtSI { input: cmp, in_ty: i1, out: ty, ..Default::default() });
        rw.replace_op(op, &[x, ext]);
        true
    }
