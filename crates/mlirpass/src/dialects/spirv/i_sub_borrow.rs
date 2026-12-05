//! the spirv op of `i_sub_borrow.rs` in mlirformat: its canonicalization patterns (upstream `SPIRVCanonicalization.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::spirv;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: SpirvRegistry<'a>> Canonicalize<'a, O> for spirv::ISubBorrowOp<'a> {
    type Patterns = (ISubBorrowFold, ());
}

// ---- canonicalization patterns ----

/// `ISubBorrowFold` (upstream's canonicalization pattern of the name)
pub struct ISubBorrowFold;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for ISubBorrowFold {
    const NAME: &'static str = "ISubBorrowFold";

    fn matches(op: &O) -> bool {
        Contains::<spirv::ISubBorrowOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        extended_binary(rw, op, true)
    }
}
