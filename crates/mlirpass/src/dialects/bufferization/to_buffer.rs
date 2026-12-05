//! `bufferization.to_buffer`: its fold and canonicalization patterns (upstream `ToBufferOp::fold`,
//! `ToBufferOp::getCanonicalizationPatterns`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, Shaped, SSA, Type};
use mlirformat::{bufferization, memref, tensor};

use super::_canonicalize::{def_of, BufferizationRegistry, DimOfCastOp, LoadOfToBuffer};
use crate::rewrite::{Canonicalize, Fold, FoldResult, Folded, Operands, Pattern, Rewriter};

/// A `to_buffer` of a `to_tensor` of a buffer of its type is that buffer
impl<'a, O: BufferizationRegistry<'a>> Fold<'a, O> for bufferization::ToBufferOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        match def_of::<O, bufferization::ToTensorOp<'a>>(ssa, ssa.operand(op, 0)) {
            Some(t) if ssa.value_type(ssa.operand(t, 0)) == ssa.value_type(ssa.result(op, 0)) => Folded::Value(ssa.operand(t, 0)).into(),
            _ => FoldResult::Failed,
        }
    }
}

// TODO (phase 4): `ToBufferToTensorFolding` (upstream `foldToBufferToTensorPair`, legacy
// `fold_to_buffer_to_tensor` of the bufferize module, not ported yet)
impl<'a, O: BufferizationRegistry<'a>> Canonicalize<'a, O> for bufferization::ToBufferOp<'a> {
    type Patterns = (ToBufferOfCast, (DimOfCastOp, (LoadOfToBuffer, ())));
}

/// A `to_buffer` of a `tensor.cast` of a ranked tensor the `to_buffer` of the cast's source, a
/// `memref.cast` back
pub struct ToBufferOfCast;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for ToBufferOfCast {
    const NAME: &'static str = "ToBufferOfCast";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::ToBufferOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(c) = def_of::<O, tensor::CastOp<'a>>(b, b.operand(op, 0)) else { return false };
        let src = b.operand(c, 0);
        let src_ty = b.value_type(src).clone();
        let Type::Shaped(st) = &src_ty else { return false };
        if st.shape.is_none() {
            return false;
        }
        let out = b.value_type(b.result(op, 0)).clone();
        let Type::Shaped(m) = &out else { return false };
        let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { shape: st.shape.clone(), elem: st.elem.clone(), ..*m.clone() }));
        let Some(old) = b.get::<bufferization::ToBufferOp<'a>>(op).cloned() else { return false };
        rw.set_before(op);
        let parts = bufferization::ToBufferOpParts { tensor: src, tensor_ty: src_ty, buffer: ty.clone() };
        let nv = rw.put(old, bufferization::ToBufferOp::state(parts, Vec::new(), None));
        let cast = memref::CastOpParts { source: nv, source_ty: ty, dest: out };
        let cv = rw.put(memref::CastOp::default(), memref::CastOp::state(cast, Vec::new(), None));
        rw.replace_op(op, &[cv]);
        true
    }
}
