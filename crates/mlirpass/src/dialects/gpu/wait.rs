//! `gpu.wait`: its canonicalization patterns (upstream `EraseRedundantGpuWaitOpPairs`,
//! `SimplifyGpuWaitOp`): dependencies on waits that wait on nothing go; a wait on nothing, or whose
//! token is unused, goes; a wait on one token is that token

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, ValueId};
use mlirformat::gpu::WaitOp;

use super::_canonicalize::{def_of, GpuRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `EraseRedundantGpuWaitOpPairs`
pub struct EraseRedundantGpuWaitOpPairs;

impl<'a, O: GpuRegistry<'a>> Pattern<'a, O> for EraseRedundantGpuWaitOpPairs {
    const NAME: &'static str = "EraseRedundantGpuWaitOpPairs";

    fn matches(op: &O) -> bool {
        Contains::<WaitOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let lone = |v: &ValueId| def_of::<O, WaitOp<'a>>(b, *v).is_some_and(|w| WaitOp::async_dependencies(b, w).is_empty());
        let deps = WaitOp::async_dependencies(b, op);
        if !deps.iter().any(lone) {
            return false;
        }
        let kept: Vec<ValueId> = deps.iter().copied().filter(|v| !lone(v)).collect();
        // gpu.wait's one group of operands
        rw.modify(op, |ssa| ssa.set_operand_group(op, 0, &kept));
        true
    }
}

/// `SimplifyGpuWaitOp`
pub struct SimplifyGpuWaitOp;

impl<'a, O: GpuRegistry<'a>> Pattern<'a, O> for SimplifyGpuWaitOp {
    const NAME: &'static str = "SimplifyGpuWaitOp";

    fn matches(op: &O) -> bool {
        Contains::<WaitOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let deps = WaitOp::async_dependencies(b, op).to_vec();
        let token = b.results(op).first().copied();
        match (deps.len(), token) {
            (0, None) => rw.erase_op(op),
            (1, Some(_)) => rw.replace_op(op, &deps),
            (_, Some(t)) if !b.has_uses(t) => rw.erase_op(op),
            _ => return false,
        }
        true
    }
}

impl<'a, O: GpuRegistry<'a>> Canonicalize<'a, O> for WaitOp<'a> {
    type Patterns = (EraseRedundantGpuWaitOpPairs, (SimplifyGpuWaitOp, ()));
}
