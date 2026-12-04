//! The folds of quant's casts (upstream `QuantOps.cpp`): a cast of the cast it undoes folds to
//! that cast's input, when the types agree (`dcast(qcast(x))`, `qcast(dcast(x))`,
//! `scast(scast(x))`)

use mlircontext::{Contains, OpId, Registry, SSA};

use crate::rewrite::{FoldResult, Folded};

/// The fold of a cast whose input an op `U` (the cast it undoes) defines
pub(super) fn undo<'a, O: Registry + Contains<U>, U>(ssa: &SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let Some(src) = ssa.defining_op(ssa.operand(op, 0)).filter(|d| ssa.is::<U>(*d)) else { return FoldResult::Failed };
    let input = ssa.operand(src, 0);
    if ssa.value_type(input) != ssa.value_type(ssa.result(op, 0)) {
        return FoldResult::Failed;
    }
    Folded::Value(input).into()
}
