//! `acc.enter_data`: its canonicalization pattern (upstream `RemoveConstantIfConditionEnterData`): a constant `if` condition

use mlircontext::{Contains, OpId};
use mlirformat::acc::EnterDataOp;

use super::_canonicalize::{constant_if_condition, AccRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `RemoveConstantIfConditionEnterData`
pub struct RemoveConstantIfConditionEnterData;

impl<'a, O: AccRegistry<'a> + Contains<EnterDataOp<'a>>> Pattern<'a, O> for RemoveConstantIfConditionEnterData {
    const NAME: &'static str = "RemoveConstantIfConditionEnterData";

    fn matches(op: &O) -> bool {
        Contains::<EnterDataOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        constant_if_condition(rw, op)
    }
}

impl<'a, O: AccRegistry<'a> + Contains<EnterDataOp<'a>>> Canonicalize<'a, O> for EnterDataOp<'a> {
    type Patterns = (RemoveConstantIfConditionEnterData, ());
}
