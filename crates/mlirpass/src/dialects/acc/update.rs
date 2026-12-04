//! `acc.update`: its canonicalization pattern (upstream `RemoveConstantIfConditionUpdate`): a constant `if` condition

use mlircontext::{Contains, OpId};
use mlirformat::acc::UpdateOp;

use super::_canonicalize::{constant_if_condition, AccRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `RemoveConstantIfConditionUpdate`
pub struct RemoveConstantIfConditionUpdate;

impl<'a, O: AccRegistry<'a> + Contains<UpdateOp<'a>>> Pattern<'a, O> for RemoveConstantIfConditionUpdate {
    const NAME: &'static str = "RemoveConstantIfConditionUpdate";

    fn matches(op: &O) -> bool {
        Contains::<UpdateOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        constant_if_condition(rw, op)
    }
}

impl<'a, O: AccRegistry<'a> + Contains<UpdateOp<'a>>> Canonicalize<'a, O> for UpdateOp<'a> {
    type Patterns = (RemoveConstantIfConditionUpdate, ());
}
