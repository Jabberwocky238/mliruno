//! `arith.addi`: its fold (upstream `AddIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, AddI};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<AddI<'a>>> Fold<'a, O> for AddI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Addi)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::AddI<'a> {
    type Patterns = (AddIAddConstant, (AddISubConstantRHS, (AddISubConstantLHS, (AddIMulNegativeOneRhs, (AddIMulNegativeOneLhs, ())))));
}

// ---- canonicalization patterns ----

/// `AddIAddConstant` (upstream's canonicalization pattern of the name)
pub struct AddIAddConstant;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for AddIAddConstant {
    const NAME: &'static str = "AddIAddConstant";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::AddI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: false, const_on_lhs: false, fold: ConstFold::Add, merge_flags: true, new: IntBin::AddI, const_first: false }.rewrite::<O, arith::AddI<'a>>(rw, op)
    }
}

/// `AddISubConstantRHS` (upstream's canonicalization pattern of the name)
pub struct AddISubConstantRHS;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for AddISubConstantRHS {
    const NAME: &'static str = "AddISubConstantRHS";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::AddI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: false, const_on_lhs: false, fold: ConstFold::Sub10, merge_flags: true, new: IntBin::AddI, const_first: false }.rewrite::<O, arith::SubI<'a>>(rw, op)
    }
}

/// `AddISubConstantLHS` (upstream's canonicalization pattern of the name)
pub struct AddISubConstantLHS;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for AddISubConstantLHS {
    const NAME: &'static str = "AddISubConstantLHS";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::AddI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: true, const_on_lhs: false, fold: ConstFold::Add, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite::<O, arith::SubI<'a>>(rw, op)
    }
}

/// `AddIMulNegativeOneRhs` (upstream's canonicalization pattern of the name)
pub struct AddIMulNegativeOneRhs;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for AddIMulNegativeOneRhs {
    const NAME: &'static str = "AddIMulNegativeOneRhs";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::AddI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (x, m) = operands2(b, op);
        let Some(mul) = def_of::<O, arith::MulI<'a>>(b, m) else { return false };
        let (y, c) = operands2(b, mul);
        if !splat_int(b, c).is_some_and(ApInt::is_all_ones) {
            return false;
        }
        let mut locs = vec![op];
        locs.extend(rw.ssa().defining_op(c));
        fuse_locs(rw, &locs);
        { { let new__ = (arith::SubI { ..Default::default() }, arith::SubI::state(arith::SubIParts { lhs: x, rhs: y, result: result_ty(rw.ssa(), op) }, Vec::new(), None)); replace_by(rw, op, new__) }; true }
    }
}

/// `AddIMulNegativeOneLhs` (upstream's canonicalization pattern of the name)
pub struct AddIMulNegativeOneLhs;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for AddIMulNegativeOneLhs {
    const NAME: &'static str = "AddIMulNegativeOneLhs";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::AddI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (m, y) = operands2(b, op);
        let Some(mul) = def_of::<O, arith::MulI<'a>>(b, m) else { return false };
        let (x, c) = operands2(b, mul);
        if !splat_int(b, c).is_some_and(ApInt::is_all_ones) {
            return false;
        }
        let mut locs = vec![op];
        locs.extend(rw.ssa().defining_op(c));
        fuse_locs(rw, &locs);
        { { let new__ = (arith::SubI { ..Default::default() }, arith::SubI::state(arith::SubIParts { lhs: y, rhs: x, result: result_ty(rw.ssa(), op) }, Vec::new(), None)); replace_by(rw, op, new__) }; true }
    }
}
