//! `arith.mulsi_extended`: its fold (upstream `MulSIExtendedOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, MulSIExtended};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<MulSIExtended<'a>>> Fold<'a, O> for MulSIExtended<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::MulsiExtended)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::MulSIExtended<'a> {
    type Patterns = (MulSIExtendedToMulI, (MulSIExtendedRHSOne, ()));
}

// ---- canonicalization patterns ----

/// `MulSIExtendedToMulI` (upstream's canonicalization pattern of the name)
pub struct MulSIExtendedToMulI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for MulSIExtendedToMulI {
    const NAME: &'static str = "MulSIExtendedToMulI";

    fn matches(op: &O) -> bool {
        Contains::<arith::MulSIExtended<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        extended_to_plain(rw, op, IntBin::MulI)
    }
}

/// `MulSIExtendedRHSOne` (upstream's canonicalization pattern of the name)
pub struct MulSIExtendedRHSOne;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for MulSIExtendedRHSOne {
    const NAME: &'static str = "MulSIExtendedRHSOne";

    fn matches(op: &O) -> bool {
        Contains::<arith::MulSIExtended<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (x, c) = operands2(b, op);
        if !splat_int(b, c).is_some_and(|v| v.is_one() && !v.is_negative() && v.width > 1) {
            return false;
        }
        let ty = b.value_type(x).clone();
        let Some(zero) = zero_attr(&ty) else { return false };
        let i1 = ty.with_element(Type::I1);
        rw.set_before(op);
        let z = constant(rw, zero, ty.clone());
        let cmp = put(rw, (cmpi_op(SLT), arith::CmpI::state(arith::CmpIParts { lhs: x, rhs: z, ty: ty.clone(), result: i1.clone() }, Vec::new(), None)));
        let ext = put(rw, (arith::ExtSI { ..Default::default() }, arith::ExtSI::state(arith::ExtSIParts { input: cmp, in_ty: i1, out: ty }, Vec::new(), None)));
        rw.replace_op(op, &[x, ext]);
        true
    }
}
