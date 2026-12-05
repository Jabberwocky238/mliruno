//! `affine.if`: its fold and its canonicalization patterns (upstream `AffineOps.cpp`)

use mlircontext::{AffineExpr, Contains, OpId, SSA};
use mlirformat::affine;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: AffineRegistry<'a>> Fold<'a, O> for affine::If<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        fold_if(ssa, op)
    }
}

impl<'a, O: AffineRegistry<'a>> Canonicalize<'a, O> for affine::If<'a> {
    type Patterns = (SimplifyDeadElse, (AlwaysTrueOrFalseIf, ()));
}

// ---- canonicalization patterns ----

/// `SimplifyDeadElse` (upstream's canonicalization pattern of the name)
pub struct SimplifyDeadElse;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SimplifyDeadElse {
    const NAME: &'static str = "SimplifyDeadElse";

    fn matches(op: &O) -> bool {
        Contains::<affine::If<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let er = b.region(op, 1);
        let Some(&blk) = b.blocks(er).first() else { return false };
        if b.block_len(blk) != 1 || !b.results(op).is_empty() {
            return false;
        }
        rw.modify(op, |s| s.erase_block(blk));
        true
    }
}

/// `AlwaysTrueOrFalseIf` (upstream's canonicalization pattern of the name)
pub struct AlwaysTrueOrFalseIf;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for AlwaysTrueOrFalseIf {
    const NAME: &'static str = "AlwaysTrueOrFalseIf";

    fn matches(op: &O) -> bool {
        Contains::<affine::If<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(set) = b.integer_set(op, "condition") else { return false };
        let empty = set.constraints == [(AffineExpr::Const(1), true)];
        let always = set.constraints == [(AffineExpr::Const(0), true)];
        let has_else = !b.blocks(b.region(op, 1)).is_empty();
        let block = if empty {
            if b.results(op).is_empty() && !has_else {
                rw.erase_op(op);
                return true;
            }
            b.blocks(b.region(op, 1))[0]
        } else if always {
            b.blocks(b.region(op, 0))[0]
        } else {
            return false;
        };
        let term = b.last_op(block).expect("terminator");
        let vals = b.operands(term).to_vec();
        rw.inline_block(block, mlircontext::At::Before(op), &[]);
        rw.replace_op(op, &vals);
        rw.erase_op(term);
        true
    }
}
