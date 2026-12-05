//! the spirv op of `i_add_carry.rs` in mlirformat: its canonicalization patterns (upstream `SPIRVCanonicalization.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::spirv;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: SpirvRegistry<'a>> Canonicalize<'a, O> for spirv::IAddCarryOp<'a> {
    type Patterns = (IAddCarryFold, ());
}

// ---- canonicalization patterns ----

/// `IAddCarryFold` (upstream's canonicalization pattern of the name)
pub struct IAddCarryFold;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for IAddCarryFold {
    const NAME: &'static str = "IAddCarryFold";

    fn matches(op: &O) -> bool {
        Contains::<spirv::IAddCarryOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        extended_binary(rw, op, false)
    }
}
