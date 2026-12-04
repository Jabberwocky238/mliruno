//! `amdgpu.lds_barrier`: its canonicalization pattern (upstream `EraseRedundantLDSBarrierOps`): a
//! barrier right before another goes

use mlircontext::{Contains, OpId};
use mlirformat::amdgpu::LDSBarrierOp;

use super::_canonicalize::AmdgpuRegistry;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `EraseRedundantLdsBarrier`
pub struct EraseRedundantLdsBarrier;

impl<'a, O: AmdgpuRegistry<'a> + Contains<LDSBarrierOp<'a>>> Pattern<'a, O> for EraseRedundantLdsBarrier {
    const NAME: &'static str = "EraseRedundantLdsBarrier";

    fn matches(op: &O) -> bool {
        Contains::<LDSBarrierOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        if !rw.ssa().next_op(op).is_some_and(|n| rw.ssa().is::<LDSBarrierOp<'a>>(n)) {
            return false;
        }
        rw.erase_op(op);
        true
    }
}

impl<'a, O: AmdgpuRegistry<'a> + Contains<LDSBarrierOp<'a>>> Canonicalize<'a, O> for LDSBarrierOp<'a> {
    type Patterns = (EraseRedundantLdsBarrier, ());
}
