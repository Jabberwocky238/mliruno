//! `tensor.concat`: its fold and canonicalization patterns (upstream `TensorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, SSA};
use mlirformat::tensor;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Fold<'a, O> for tensor::ConcatOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(TensorFold::Concat)
    }
}

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::ConcatOp<'a> {
    type Patterns = (SingleInputConcatOp, (InferConcatOperandTypes, (InferConcatResultType, ())));
}

/// `SingleInputConcatOp` (upstream's canonicalization pattern of the name)
pub struct SingleInputConcatOp;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for SingleInputConcatOp {
    const NAME: &'static str = "SingleInputConcatOp";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ConcatOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let [v] = b.operands(op)[..] else { return false };
        let rt = result_ty(b, op);
        replace_with_cast(rw, op, v, rt);
        true
    }
}

/// `InferConcatOperandTypes` (upstream's canonicalization pattern of the name)
pub struct InferConcatOperandTypes;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for InferConcatOperandTypes {
    const NAME: &'static str = "InferConcatOperandTypes";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ConcatOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let dim = concat_dim(b, op);
        let Some(inferred) = concat_type(b, b.operands(op), dim) else { return false };
        let mut shape = inferred.dims().unwrap_or_default();
        let mut casts = Vec::new();
        for (i, v) in b.operands(op).iter().enumerate() {
            let Some(d) = b.value_type(*v).dims() else { return false };
            shape[dim] = d[dim];
            let t = Tn::tensor(&shape, inferred.element_type().clone(), Vec::new());
            if !preserves_static(&t, b.value_type(*v)) {
                casts.push((i, *v, t));
            }
        }
        if casts.is_empty() {
            return false;
        }
        rw.set_before(op);
        for (i, v, t) in casts {
            let c = tensor_cast(rw, v, t);
            rw.set_operand(op, i, c);
        }
        true
    }
}

/// `InferConcatResultType` (upstream's canonicalization pattern of the name)
pub struct InferConcatResultType;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for InferConcatResultType {
    const NAME: &'static str = "InferConcatResultType";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ConcatOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let dim = concat_dim(b, op);
        let inputs = b.operands(op).to_vec();
        let Some(inferred) = concat_type(b, &inputs, dim) else { return false };
        let rt = result_ty(b, op);
        if preserves_static(&inferred, &rt) {
            return false;
        }
        let Some(concat) = b.get::<tensor::ConcatOp<'a>>(op).cloned() else { return false };
        let parts = tensor::ConcatOpParts { inputs_ty: types(b, &inputs), inputs, result: inferred };
        rw.set_before(op);
        let n = rw.put(concat, tensor::ConcatOp::state(parts, Vec::new(), None));
        replace_with_cast(rw, op, n, rt);
        true
    }
}
