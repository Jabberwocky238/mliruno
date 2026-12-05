//! the spirv op of `u_mod.rs` in mlirformat: its fold (upstream `UModOp::fold`, in `_canonicalize.rs` with the other spirv ops'); its canonicalization patterns (upstream `SPIRVCanonicalization.cpp`)

use alloc::vec::Vec;
use mlircontext::{ApInt, Contains, OpId, SSA};
use mlirformat::spirv;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: SpirvRegistry<'a>> Fold<'a, O> for spirv::UModOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(SpirvFold::UMod)
    }
}

impl<'a, O: SpirvRegistry<'a>> Canonicalize<'a, O> for spirv::UModOp<'a> {
    type Patterns = (UModSimplification, ());
}

// ---- canonicalization patterns ----

/// `UModSimplification` (upstream's canonicalization pattern of the name)
pub struct UModSimplification;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for UModSimplification {
    const NAME: &'static str = "UModSimplification";

    fn matches(op: &O) -> bool {
        Contains::<spirv::UModOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(prev) = def_of::<O, spirv::UModOp<'a>>(b, b.operand(op, 0)) else { return false };
        let (Some(p), Some(c)) = (constant(b, b.operand(prev, 1)), constant(b, b.operand(op, 1))) else { return false };
        let n = p.values.len().max(c.values.len());
        if !(0..n).all(|i| matches!((p.at(i).int(), c.at(i).int()), (Some(x), Some(y)) if x.urem(y).is_some_and(ApInt::is_zero))) {
            return false;
        }
        let ops = [b.operand(prev, 0), b.operand(op, 1)];
        let ty = b.value_type(b.result(op, 0)).clone();
        replace_by(rw, op, (spirv::UModOp { ..Default::default() }, spirv::UModOp::state(spirv::UModOpParts { operand1: ops[0], operand2: ops[1], result: ty }, Vec::new(), None)));
        true
    }
}
