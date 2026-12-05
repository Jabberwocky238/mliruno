//! `tensor.bitcast`: its canonicalization pattern (upstream `TensorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId};
use mlirformat::tensor;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::BitcastOp<'a> {
    type Patterns = (ChainedTensorBitcast, ());
}

/// `ChainedTensorBitcast` (upstream's canonicalization pattern of the name)
pub struct ChainedTensorBitcast;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ChainedTensorBitcast {
    const NAME: &'static str = "ChainedTensorBitcast";

    fn matches(op: &O) -> bool {
        Contains::<tensor::BitcastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(inner) = def_of::<O, tensor::BitcastOp<'a>>(b, b.operand(op, 0)) else { return false };
        let (source, dest) = (b.operand(inner, 0), result_ty(b, op));
        let parts = tensor::BitcastOpParts { source, source_ty: b.value_type(source).clone(), dest };
        rw.replace_with(op, tensor::BitcastOp::default(), tensor::BitcastOp::state(parts, Vec::new(), None));
        true
    }
}
