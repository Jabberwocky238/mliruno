//! `cf.assert`: its canonicalization pattern (upstream `AssertOp::canonicalize`)

use mlircontext::{Contains, OpId};
use mlirformat::cf;

use super::_canonicalize::{const_int, CfRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: CfRegistry<'a>> Canonicalize<'a, O> for cf::Assert<'a> {
    type Patterns = (AssertTrue, ());
}

/// An assert of a true constant goes
pub struct AssertTrue;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for AssertTrue {
    const NAME: &'static str = "AssertTrue";

    fn matches(op: &O) -> bool {
        Contains::<cf::Assert<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if !const_int(b, b.operand(op, 0)).is_some_and(|c| c.is_one()) {
            return false;
        }
        rw.erase_op(op);
        true
    }
}
