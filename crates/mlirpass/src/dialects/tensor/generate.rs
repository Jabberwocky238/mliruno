//! `tensor.generate`: its canonicalization pattern (upstream `TensorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, Type};
use mlirformat::tensor;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::GenerateOp<'a> {
    type Patterns = (StaticTensorGenerate, ());
}

/// `StaticTensorGenerate` (upstream's canonicalization pattern of the name)
pub struct StaticTensorGenerate;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for StaticTensorGenerate {
    const NAME: &'static str = "StaticTensorGenerate";

    fn matches(op: &O) -> bool {
        Contains::<tensor::GenerateOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let ty = result_ty(b, op);
        let (new_ty, kept) = static_dims(b, &ty, b.operands(op));
        if new_ty == ty {
            return false;
        }
        let region = b.region(op, 0);
        // the region of the parts: state makes it empty whatever id it is given; the old one's
        let parts = tensor::GenerateOpParts { dynamic_extents: kept, body: region, dynamic_extents_ty: Type::Index, result: new_ty };
        rw.set_before(op);
        let new = rw.create(tensor::GenerateOp::default(), tensor::GenerateOp::state(parts, Vec::new(), None));
        let into = rw.ssa().region(new, 0);
        rw.inline_region(region, into, 0);
        let v = rw.ssa().result(new, 0);
        replace_with_cast(rw, op, v, ty);
        true
    }
}
