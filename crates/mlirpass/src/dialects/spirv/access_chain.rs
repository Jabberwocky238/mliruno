//! the spirv op of `access_chain.rs` in mlirformat: its canonicalization patterns (upstream `SPIRVCanonicalization.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId};
use mlirformat::spirv;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: SpirvRegistry<'a>> Canonicalize<'a, O> for spirv::AccessChainOp<'a> {
    type Patterns = (CombineChainedAccessChain, ());
}

// ---- canonicalization patterns ----

/// `CombineChainedAccessChain` (upstream's canonicalization pattern of the name)
pub struct CombineChainedAccessChain;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for CombineChainedAccessChain {
    const NAME: &'static str = "CombineChainedAccessChain";

    fn matches(op: &O) -> bool {
        Contains::<spirv::AccessChainOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(parent) = def_of::<O, spirv::AccessChainOp<'a>>(b, b.operand(op, 0)) else { return false };
        let base_ptr = b.operand(parent, 0);
        let mut indices = b.operands(parent)[1..].to_vec();
        indices.extend_from_slice(&b.operands(op)[1..]);
        let parts = spirv::AccessChainOpParts { base_ptr, base_ptr_ty: b.value_type(base_ptr).clone(), indices_ty: types(b, &indices), indices, component_ptr: result_ty(b, op) };
        rw.replace_with(op, spirv::AccessChainOp::default(), spirv::AccessChainOp::state(parts, Vec::new(), None));
        true
    }
}
