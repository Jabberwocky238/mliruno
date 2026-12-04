//! `arith.xori`: its fold (upstream `XOrIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::XOrI;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<XOrI<'a>>> Fold<'a, O> for XOrI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Xori)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::XOrI, benefit = 2)]
    fn x_or_i_x_or_i_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::XOrI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::XOrI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Xor, merge_flags: false, new: IntBin::XOrI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::XOrI, benefit = 3, name = "XOrIOfExtUI")]
    fn x_or_i_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::XOrI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::XOrI, true, Nneg::Both)
    }

    #[rewrite(arith::XOrI, benefit = 3, name = "XOrIOfExtSI")]
    fn x_or_i_of_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::XOrI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::XOrI, false, Nneg::Both)
    }

    #[rewrite(arith::XOrI, benefit = 2)]
    fn x_or_i_not_cmp_i<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::XOrI<'a>) -> bool {
        let b = &*rw.body;
        let (l, r) = b.operands2(op);
        let Some(cmp) = b.def_of::<arith::CmpI>(l) else { return false };
        if !b.int_attr(r).is_some_and(|(v, t)| v.is_one() && matches!(t, Type::Integer { width: 1, .. })) {
            return false;
        }
        let Some(p) = pred_of(b[cmp].get("predicate").as_ref()) else { return false };
        let inverted = match p {
            EQ => NE,
            NE => EQ,
            SLT => SGE,
            SLE => SGT,
            SGT => SLE,
            SGE => SLT,
            ULT => UGE,
            ULE => UGT,
            UGT => ULE,
            _ => ULT,
        };
        let (a, c) = b.operands2(cmp);
        rw.fuse_locs(&[op, cmp]);
        {
            let (ty, rt) = (rw.body[a].ty.clone(), rw.body.result_ty(op));
            rw.replace_by(op, arith::CmpI { predicate: arith::CmpIPredicate::try_from(inverted).expect("case"), lhs: a, rhs: c, ty, result: rt, ..Default::default() });
            true
        }
    }
