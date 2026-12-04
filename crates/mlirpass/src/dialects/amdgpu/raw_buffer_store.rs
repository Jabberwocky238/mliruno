//! `amdgpu.raw_buffer_store`: its canonicalization pattern (upstream `RemoveStaticallyOobBufferLoads` /
//! `RemoveStaticallyOobBufferWrites`): an access statically out of bounds reads zero / writes nothing

use alloc::vec::Vec;
use mlircontext::{Contains, OpId};
use mlirformat::{amdgpu::RawBufferStoreOp, arith};

use super::_canonicalize::{out_of_bounds, zero, AmdgpuRegistry, RawBuffer};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `RemoveStaticallyOobBufferOps` on `amdgpu.raw_buffer_store`
pub struct RemoveStaticallyOobRawBufferStoreOp;

impl<'a, O: AmdgpuRegistry<'a> + Contains<RawBufferStoreOp<'a>>> Pattern<'a, O> for RemoveStaticallyOobRawBufferStoreOp {
    const NAME: &'static str = "RemoveStaticallyOobBufferOps";

    fn matches(op: &O) -> bool {
        Contains::<RawBufferStoreOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(o) = b.get::<RawBufferStoreOp<'a>>(op) else { return false };
        if !out_of_bounds(b, &o.addressing(b, op)) {
            return false;
        }
        match b.results(op).first() {
            Some(r) => {
                let ty = b.value_type(*r).clone();
                let Some(value) = zero(&ty) else { return false };
                rw.set_before(op);
                let state = arith::Constant::state(arith::ConstantParts { result: ty }, Vec::new(), None);
                let v = rw.put(arith::Constant { value }, state);
                rw.replace_op(op, &[v]);
            }
            None => rw.erase_op(op),
        }
        true
    }
}

impl<'a, O: AmdgpuRegistry<'a> + Contains<RawBufferStoreOp<'a>>> Canonicalize<'a, O> for RawBufferStoreOp<'a> {
    type Patterns = (RemoveStaticallyOobRawBufferStoreOp, ());
}
