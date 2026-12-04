//! `acc.kernel_environment`: its canonicalization pattern (upstream `RemoveEmptyKernelEnvironment`):
//! an empty environment goes, leaving an `acc.wait` for what it waited on

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, Type, ValueId};
use mlirformat::acc::{KernelEnvironmentOp, WaitOp, WaitOpParts};

use super::_canonicalize::AccRegistry;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `RemoveEmptyKernelEnvironment`
pub struct RemoveEmptyKernelEnvironment;

impl<'a, O: AccRegistry<'a> + Contains<KernelEnvironmentOp<'a>> + Contains<WaitOp<'a>>> Pattern<'a, O> for RemoveEmptyKernelEnvironment {
    const NAME: &'static str = "RemoveEmptyKernelEnvironment";

    fn matches(op: &O) -> bool {
        Contains::<KernelEnvironmentOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let block = b.blocks(b.region(op, 0))[0];
        if b.first_op(block).is_some() {
            return false;
        }
        let Some(k) = b.get::<KernelEnvironmentOp<'a>>(op) else { return false };
        let wait_operands = KernelEnvironmentOp::wait_operands(b, op).to_vec();
        if wait_operands.is_empty() && !k.wait_only {
            rw.erase_op(op);
            return true;
        }
        let wait_devnum = KernelEnvironmentOp::wait_devnum(b, op).to_vec();
        let ty = |vs: &[ValueId]| vs.iter().map(|v| b.value_type(*v).clone()).collect::<Vec<_>>();
        let parts = WaitOpParts {
            wait_operands_ty: ty(&wait_operands),
            wait_devnum_ty: ty(&wait_devnum),
            wait_operands,
            async_operand: Vec::new(),
            wait_devnum,
            if_cond: Vec::new(),
            async_operand_ty: Vec::new(),
            if_cond_ty: Type::int(1),
        };
        let state = WaitOp::state(parts, Vec::new(), None);
        rw.set_before(op);
        rw.create(WaitOp::default(), state);
        rw.erase_op(op);
        true
    }
}

impl<'a, O: AccRegistry<'a> + Contains<KernelEnvironmentOp<'a>> + Contains<WaitOp<'a>>> Canonicalize<'a, O> for KernelEnvironmentOp<'a> {
    type Patterns = (RemoveEmptyKernelEnvironment, ());
}
