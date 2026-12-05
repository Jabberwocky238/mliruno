//! `tensor.empty`: its canonicalization pattern (upstream `TensorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, Type};
use mlirformat::tensor;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::EmptyOp<'a> {
    type Patterns = (ReplaceEmptyTensorStaticShapeDims, ());
}

/// `ReplaceEmptyTensorStaticShapeDims` (upstream's canonicalization pattern of the name)
pub struct ReplaceEmptyTensorStaticShapeDims;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ReplaceEmptyTensorStaticShapeDims {
    const NAME: &'static str = "ReplaceEmptyTensorStaticShapeDims";

    fn matches(op: &O) -> bool {
        Contains::<tensor::EmptyOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let ty = result_ty(b, op);
        let (new_ty, kept) = static_dims(b, &ty, b.operands(op));
        if new_ty == ty {
            return false;
        }
        let parts = tensor::EmptyOpParts { dynamic_sizes: kept, dynamic_sizes_ty: Type::Index, result: new_ty };
        rw.set_before(op);
        let n = rw.put(tensor::EmptyOp::default(), tensor::EmptyOp::state(parts, Vec::new(), None));
        replace_with_cast(rw, op, n, ty);
        true
    }
}
