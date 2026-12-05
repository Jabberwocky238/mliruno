//! `omp.atomic.update`: its canonicalization pattern (upstream `AtomicUpdateOp::canonicalize`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId};
use mlirformat::omp;

use super::_canonicalize::OmpRegistry;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: OmpRegistry<'a>> Canonicalize<'a, O> for omp::AtomicUpdateOp<'a> {
    type Patterns = (OmpAtomicUpdate, ());
}

/// An update whose region yields its argument goes; one that yields a value from outside is a
/// write of that value
pub struct OmpAtomicUpdate;

impl<'a, O: OmpRegistry<'a>> Pattern<'a, O> for OmpAtomicUpdate {
    const NAME: &'static str = "OmpAtomicUpdate";

    fn matches(op: &O) -> bool {
        Contains::<omp::AtomicUpdateOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(&block) = b.regions(op).first().and_then(|r| b.blocks(*r).first()) else { return false };
        let Some(first) = b.first_op(block) else { return false };
        if !b.is::<omp::YieldOp<'a>>(first) {
            return false;
        }
        let (Some(&yielded), Some(&arg)) = (b.operands(first).first(), b.args(block).first()) else { return false };
        if yielded == arg {
            rw.erase_op(op);
            return true;
        }
        let Some(u) = b.get::<omp::AtomicUpdateOp<'a>>(op) else { return false };
        let write = omp::AtomicWriteOp { hint: u.hint.clone(), memory_order: u.memory_order.clone() };
        let x = b.operand(op, 0);
        let parts = omp::AtomicWriteOpParts { x, expr: yielded, x_ty: b.value_type(x).clone(), expr_ty: b.value_type(yielded).clone() };
        rw.replace_with(op, write, omp::AtomicWriteOp::state(parts, Vec::new(), None));
        true
    }
}
