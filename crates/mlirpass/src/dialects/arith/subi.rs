//! `arith.subi`: its fold (upstream `SubIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, SubI};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<SubI<'a>>> Fold<'a, O> for SubI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Subi)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::SubI<'a> {
    type Patterns = (SubIRHSAddConstant, (SubILHSAddConstant, (SubIRHSSubConstantRHS, (SubIRHSSubConstantLHS, (SubILHSSubConstantRHS, (SubILHSSubConstantLHS, (SubISubILHSRHSLHS, ())))))));
}

// ---- canonicalization patterns ----

/// `SubIRHSAddConstant` (upstream's canonicalization pattern of the name)
pub struct SubIRHSAddConstant;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SubIRHSAddConstant {
    const NAME: &'static str = "SubIRHSAddConstant";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::SubI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: false, const_on_lhs: false, fold: ConstFold::Sub01, merge_flags: false, new: IntBin::AddI, const_first: false }.rewrite::<O, arith::AddI<'a>>(rw, op)
    }
}

/// `SubILHSAddConstant` (upstream's canonicalization pattern of the name)
pub struct SubILHSAddConstant;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SubILHSAddConstant {
    const NAME: &'static str = "SubILHSAddConstant";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::SubI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: false, const_on_lhs: true, fold: ConstFold::Sub10, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite::<O, arith::AddI<'a>>(rw, op)
    }
}

/// `SubIRHSSubConstantRHS` (upstream's canonicalization pattern of the name)
pub struct SubIRHSSubConstantRHS;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SubIRHSSubConstantRHS {
    const NAME: &'static str = "SubIRHSSubConstantRHS";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::SubI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: false, const_on_lhs: false, fold: ConstFold::Add, merge_flags: true, new: IntBin::SubI, const_first: false }.rewrite::<O, arith::SubI<'a>>(rw, op)
    }
}

/// `SubIRHSSubConstantLHS` (upstream's canonicalization pattern of the name)
pub struct SubIRHSSubConstantLHS;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SubIRHSSubConstantLHS {
    const NAME: &'static str = "SubIRHSSubConstantLHS";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::SubI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: true, const_on_lhs: false, fold: ConstFold::Sub01, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite::<O, arith::SubI<'a>>(rw, op)
    }
}

/// `SubILHSSubConstantRHS` (upstream's canonicalization pattern of the name)
pub struct SubILHSSubConstantRHS;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SubILHSSubConstantRHS {
    const NAME: &'static str = "SubILHSSubConstantRHS";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::SubI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: false, const_on_lhs: true, fold: ConstFold::Add, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite::<O, arith::SubI<'a>>(rw, op)
    }
}

/// `SubILHSSubConstantLHS` (upstream's canonicalization pattern of the name)
pub struct SubILHSSubConstantLHS;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SubILHSSubConstantLHS {
    const NAME: &'static str = "SubILHSSubConstantLHS";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::SubI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: true, const_on_lhs: true, fold: ConstFold::Sub10, merge_flags: true, new: IntBin::AddI, const_first: false }.rewrite::<O, arith::SubI<'a>>(rw, op)
    }
}

/// `SubISubILHSRHSLHS` (upstream's canonicalization pattern of the name)
pub struct SubISubILHSRHSLHS;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SubISubILHSRHSLHS {
    const NAME: &'static str = "SubISubILHSRHSLHS";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::SubI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (s, x2) = operands2(b, op);
        let Some(sub) = def_of::<O, arith::SubI<'a>>(b, s) else { return false };
        let (x, y) = operands2(b, sub);
        if x != x2 {
            return false;
        }
        let ty = b.value_type(y).clone();
        let Some(zero) = zero_attr(&ty) else { return false };
        let flags = overflow_attr(overflow(prop(b, sub, "overflowFlags").as_ref()) & overflow(prop(b, op, "overflowFlags").as_ref()));
        fuse_locs(rw, &[op, sub]);
        rw.set_before(op);
        let c = constant(rw, zero, ty);
        {
            let t = result_ty(rw.ssa(), op);
            replace_by(rw, op, (arith::SubI { overflow_flags: Some(flags), ..Default::default() }, arith::SubI::state(arith::SubIParts { lhs: c, rhs: y, result: t }, Vec::new(), None)));
            true
        }
    }
}
