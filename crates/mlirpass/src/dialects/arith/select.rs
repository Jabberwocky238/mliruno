//! `arith.select`: its fold (upstream `SelectOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::Select;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<Select<'a>>> Fold<'a, O> for Select<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Select)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::Select, benefit = 2)]
    fn select_not_cond<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let (c, t, f) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let Some(xor) = b.def_of::<arith::XOrI>(c) else { return false };
        let (p, ones) = b.operands2(xor);
        if !b.int_attr(ones).is_some_and(|(v, _)| v.is_all_ones()) {
            return false;
        }
        let mut locs = vec![op];
        locs.extend(rw.body.def_op(ones));
        rw.fuse_locs(&locs);
        { rw.replace_by(op, arith::Select { condition: p, true_value: f, false_value: t, condition_ty: rw.body[p].ty.clone(), result: rw.body.result_ty(op), ..Default::default() }); true }
    }

    #[rewrite(arith::Select, benefit = 2)]
    fn redundant_select_false<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let (p, a, s) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let Some(inner) = b.def_of::<arith::Select>(s) else { return false };
        if b[inner].operands()[0] != p {
            return false;
        }
        let c = b[inner].operands()[2];
        rw.fuse_locs(&[op, inner]);
        { rw.replace_by(op, arith::Select { condition: p, true_value: a, false_value: c, condition_ty: rw.body[p].ty.clone(), result: rw.body.result_ty(op), ..Default::default() }); true }
    }

    #[rewrite(arith::Select, benefit = 2)]
    fn redundant_select_true<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let (p, s, c) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let Some(inner) = b.def_of::<arith::Select>(s) else { return false };
        if b[inner].operands()[0] != p {
            return false;
        }
        let a = b[inner].operands()[1];
        rw.fuse_locs(&[op, inner]);
        { rw.replace_by(op, arith::Select { condition: p, true_value: a, false_value: c, condition_ty: rw.body[p].ty.clone(), result: rw.body.result_ty(op), ..Default::default() }); true }
    }

    #[rewrite(arith::Select)]
    fn select_i1_to_not<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let (p, t, f) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let i1 = |v: ValueId, want: bool| b.int_attr(v).is_some_and(|(x, ty)| matches!(ty, Type::Integer { width: 1, .. }) && x.is_one() == want);
        if !i1(t, false) || !i1(f, true) {
            return false;
        }
        rw.set_before(op);
        let one = rw.constant(Attribute::Bool(true), Type::I1);
        { rw.replace_by(op, arith::XOrI { lhs: p, rhs: one, result: rw.body.result_ty(op), ..Default::default() }); true }
    }

    #[rewrite(arith::Select, benefit = 2, name = "SelectCmpIToMinMax")]
    fn select_cmp_i_to_min_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let (c, t, f) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let Some(cmp) = b.def_of::<arith::CmpI>(c) else { return false };
        let (x, y) = b.operands2(cmp);
        let Some(p) = pred_of(b[cmp].get("predicate").as_ref()) else { return false };
        // (min, signed) of the select as the compare reads
        let (min, signed) = match p {
            SLT | SLE => (true, true),
            SGT | SGE => (false, true),
            ULT | ULE => (true, false),
            UGT | UGE => (false, false),
            _ => return false,
        };
        let min = if (t, f) == (x, y) {
            min
        } else if (t, f) == (y, x) {
            !min
        } else {
            return false;
        };
        rw.fuse_locs(&[op, cmp]);
        let ty = rw.body.result_ty(op);
        let new: Boxed<'_> = match (min, signed) {
            (true, true) => alloc::boxed::Box::new(arith::MinSI { lhs: x, rhs: y, result: ty, ..Default::default() }),
            (false, true) => alloc::boxed::Box::new(arith::MaxSI { lhs: x, rhs: y, result: ty, ..Default::default() }),
            (true, false) => alloc::boxed::Box::new(arith::MinUI { lhs: x, rhs: y, result: ty, ..Default::default() }),
            (false, false) => alloc::boxed::Box::new(arith::MaxUI { lhs: x, rhs: y, result: ty, ..Default::default() }),
        };
        rw.replace_new(op, new)
    }

    #[rewrite(arith::Select, name = "SelectToExtUI")]
    fn select_to_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let ty = b[b[op].results[0]].ty.clone();
        if !matches!(ty, Type::Integer { width, .. } if width != 1) {
            return false;
        }
        let (c, t, f) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let is = |v: ValueId, one: bool| b.splat_int(v).is_some_and(|x| if one { x.is_one() } else { x.is_zero() });
        if is(t, true) && is(f, false) {
            return { rw.replace_by(op, arith::ExtUI { input: c, in_ty: rw.body[c].ty.clone(), out: rw.body.result_ty(op), ..Default::default() }); true };
        }
        if is(t, false) && is(f, true) {
            let cty = b[c].ty.clone();
            rw.set_before(op);
            let one = rw.constant(Const::int(ApInt::new(1, 1), cty.clone()).into(), cty.clone());
            let x = { rw.set_before(op); rw.put(arith::XOrI { lhs: c, rhs: one, result: cty, ..Default::default() }) };
            return { rw.replace_by(op, arith::ExtUI { input: x, in_ty: rw.body[x].ty.clone(), out: rw.body.result_ty(op), ..Default::default() }); true };
        }
        false
    }
