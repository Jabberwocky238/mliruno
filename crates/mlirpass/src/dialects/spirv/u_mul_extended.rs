//! the spirv op of `u_mul_extended.rs` in mlirformat: its canonicalization patterns (upstream `SPIRVCanonicalization.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::spirv;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: SpirvRegistry<'a>> Canonicalize<'a, O> for spirv::UMulExtendedOp<'a> {
    type Patterns = (UMulExtendedFold, (UMulExtendedOpXOne, ()));
}

// ---- canonicalization patterns ----

/// `UMulExtendedFold` (upstream's canonicalization pattern of the name)
pub struct UMulExtendedFold;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for UMulExtendedFold {
    const NAME: &'static str = "UMulExtendedFold";

    fn matches(op: &O) -> bool {
        Contains::<spirv::UMulExtendedOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        mul_extended(rw, op, false)
    }
}

/// `UMulExtendedOpXOne` (upstream's canonicalization pattern of the name)
pub struct UMulExtendedOpXOne;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for UMulExtendedOpXOne {
    const NAME: &'static str = "UMulExtendedOpXOne";

    fn matches(op: &O) -> bool {
        Contains::<spirv::UMulExtendedOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let (lhs, rhs) = (rw.ssa().operand(op, 0), rw.ssa().operand(op, 1));
        if !is_int(rw.ssa(), rhs, 1) {
            return false;
        }
        rw.set_before(op);
        let ct = rw.ssa().value_type(lhs).clone();
        let z = spirv_constant(rw, zero_of(&ct), ct);
        construct(rw, op, &[lhs, z]);
        true
    }
}
