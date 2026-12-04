//! `acc.exit_data`: its canonicalization pattern (upstream `RemoveConstantIfConditionExitData`): a constant `if` condition

use mlircontext::{Contains, OpId};
use mlirformat::acc::ExitDataOp;

use super::_canonicalize::{constant_if_condition, AccRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `RemoveConstantIfConditionExitData`
pub struct RemoveConstantIfConditionExitData;

impl<'a, O: AccRegistry<'a> + Contains<ExitDataOp<'a>>> Pattern<'a, O> for RemoveConstantIfConditionExitData {
    const NAME: &'static str = "RemoveConstantIfConditionExitData";

    fn matches(op: &O) -> bool {
        Contains::<ExitDataOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        constant_if_condition(rw, op)
    }
}

impl<'a, O: AccRegistry<'a> + Contains<ExitDataOp<'a>>> Canonicalize<'a, O> for ExitDataOp<'a> {
    type Patterns = (RemoveConstantIfConditionExitData, ());
}
