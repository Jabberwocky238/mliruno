//! `acc.atomic.update`: its canonicalization pattern (upstream `AtomicUpdateOp::canonicalize`): an
//! update that yields its argument is no update; one that yields a value from outside is a write

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, Type};
use mlirformat::acc::{AtomicUpdateOp, AtomicWriteOp, AtomicWriteOpParts, YieldOp};

use super::_canonicalize::AccRegistry;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `AccAtomicUpdate`
pub struct AccAtomicUpdate;

impl<'a, O: AccRegistry<'a> + Contains<AtomicUpdateOp<'a>> + Contains<AtomicWriteOp<'a>> + Contains<YieldOp<'a>>> Pattern<'a, O> for AccAtomicUpdate {
    const NAME: &'static str = "AccAtomicUpdate";

    fn matches(op: &O) -> bool {
        Contains::<AtomicUpdateOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(&block) = b.blocks(b.region(op, 0)).first() else { return false };
        let Some(first) = b.first_op(block) else { return false };
        if !b.is::<YieldOp<'a>>(first) {
            return false;
        }
        let (Some(&yielded), Some(&arg)) = (b.operands(first).first(), b.args(block).first()) else { return false };
        if yielded == arg {
            rw.erase_op(op);
            return true;
        }
        let x = AtomicUpdateOp::x(b, op);
        let if_cond = AtomicUpdateOp::if_cond(b, op).to_vec();
        let (x_ty, expr_ty) = (b.value_type(x).clone(), b.value_type(yielded).clone());
        let state = AtomicWriteOp::state(AtomicWriteOpParts { x, expr: yielded, if_cond, x_ty, expr_ty, if_cond_ty: Type::int(1) }, Vec::new(), None);
        rw.set_before(op);
        rw.create(AtomicWriteOp::default(), state);
        rw.erase_op(op);
        true
    }
}

impl<'a, O: AccRegistry<'a> + Contains<AtomicUpdateOp<'a>> + Contains<AtomicWriteOp<'a>> + Contains<YieldOp<'a>>> Canonicalize<'a, O> for AtomicUpdateOp<'a> {
    type Patterns = (AccAtomicUpdate, ());
}
