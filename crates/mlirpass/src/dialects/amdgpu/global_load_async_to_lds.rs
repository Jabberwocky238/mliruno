//! `amdgpu.global_load_async_to_lds`: its canonicalization pattern (upstream
//! `FoldGlobalLoadAsyncToLDSConstantMask`): a constant mask: zero loads nothing (the op goes), any
//! other loads all (the mask goes)

use mlircontext::{Const, Contains, OpId};
use mlirformat::amdgpu::GlobalLoadAsyncToLDSOp;

use super::_canonicalize::{constant_of, AmdgpuRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `FoldGlobalLoadAsyncToLdsConstantMask`
pub struct FoldGlobalLoadAsyncToLdsConstantMask;

impl<'a, O: AmdgpuRegistry<'a> + Contains<GlobalLoadAsyncToLDSOp<'a>>> Pattern<'a, O> for FoldGlobalLoadAsyncToLdsConstantMask {
    const NAME: &'static str = "FoldGlobalLoadAsyncToLdsConstantMask";

    fn matches(op: &O) -> bool {
        Contains::<GlobalLoadAsyncToLDSOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(&mask) = GlobalLoadAsyncToLDSOp::mask(b, op).first() else { return false };
        let Some(m) = constant_of(b, mask).and_then(|a| Const::try_from(&a).ok()).and_then(|k| k.as_int()) else { return false };
        if m.is_zero() {
            rw.erase_op(op);
            return true;
        }
        // the groups as declared: src, srcIndices, dst, dstIndices, mask (4)
        rw.modify(op, |ssa| ssa.set_operand_group(op, 4, &[]));
        true
    }
}

impl<'a, O: AmdgpuRegistry<'a> + Contains<GlobalLoadAsyncToLDSOp<'a>>> Canonicalize<'a, O> for GlobalLoadAsyncToLDSOp<'a> {
    type Patterns = (FoldGlobalLoadAsyncToLdsConstantMask, ());
}
