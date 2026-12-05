//! the spirv op of `s_mul_extended.rs` in mlirformat: its canonicalization patterns (upstream `SPIRVCanonicalization.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::spirv;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: SpirvRegistry<'a>> Canonicalize<'a, O> for spirv::SMulExtendedOp<'a> {
    type Patterns = (SMulExtendedFold, ());
}

// ---- canonicalization patterns ----

/// `SMulExtendedFold` (upstream's canonicalization pattern of the name)
pub struct SMulExtendedFold;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for SMulExtendedFold {
    const NAME: &'static str = "SMulExtendedFold";

    fn matches(op: &O) -> bool {
        Contains::<spirv::SMulExtendedOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        mul_extended(rw, op, true)
    }
}
