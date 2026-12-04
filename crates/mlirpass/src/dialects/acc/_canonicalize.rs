//! What acc's canonicalization patterns share (upstream `OpenACC.cpp`): an op whose `if` condition
//! is a constant runs always (the condition goes) or never (the op goes)

use mlircontext::{Contains, OpId, Registry, ValueId, SSA};
use mlirformat::arith;

use crate::rewrite::Rewriter;

/// What acc's patterns ask of a registry: the constants a condition may be
pub(super) trait AccRegistry<'a>: Registry + Contains<arith::Constant<'a>> {}

impl<'a, O: Registry + Contains<arith::Constant<'a>>> AccRegistry<'a> for O {}

/// The integer value of `v`, if an `arith.constant` defines it
fn int_constant<'a, O: AccRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<i128> {
    let d = ssa.defining_op(v)?;
    ssa.get::<arith::Constant<'a>>(d)?.value.int().ok()
}

/// The group of `op`'s operands that is its `if` condition (ODS `ifCond`)
fn if_group<O: Registry>(ssa: &SSA<'_, O>, op: OpId) -> Option<usize> {
    ssa.spec(op).operands.iter().position(|g| g.name == "ifCond")
}

/// The value of `op`'s `if` condition, if it has one that is a constant
pub(super) fn constant_if<'a, O: AccRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<bool> {
    let g = if_group(ssa, op)?;
    let &[c] = ssa.operand_group(op, g) else { return None };
    int_constant(ssa, c).map(|v| v != 0)
}

/// `op` without its `if` condition
pub(super) fn drop_if<'a, O: AccRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) {
    let Some(g) = if_group(rw.ssa(), op) else { return };
    rw.modify(op, |ssa| ssa.set_operand_group(op, g, &[]));
}

/// An op of a constant `if` condition: the condition goes when it holds, the op when it does not
pub(super) fn constant_if_condition<'a, O: AccRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let Some(c) = constant_if(rw.ssa(), op) else { return false };
    if c {
        drop_if(rw, op);
    } else {
        rw.erase_op(op);
    }
    true
}
