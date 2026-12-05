//! `tensor.dim`: its fold and canonicalization patterns (upstream `TensorOps.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Contains, Dim, OpId, Type, SSA};
use mlirformat::{arith, tensor, Ofr};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Fold<'a, O> for tensor::DimOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(TensorFold::Dim)
    }
}

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::DimOp<'a> {
    type Patterns = (DimOfCastOp, (DimOfReshapeOp, (FoldEmptyTensorWithDimOp, ())));
}

// TODO: DimOfDestStyleOp needs DestinationStyleOpInterface (the op's inits), not in mlirformat yet

/// `DimOfCastOp` (upstream's canonicalization pattern of the name)
pub struct DimOfCastOp;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for DimOfCastOp {
    const NAME: &'static str = "DimOfCastOp";

    fn matches(op: &O) -> bool {
        Contains::<tensor::DimOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(cast) = def_of::<O, tensor::CastOp<'a>>(b, b.operand(op, 0)) else { return false };
        let src = b.operand(cast, 0);
        rw.modify(op, |b| b.set_operand(op, 0, src));
        true
    }
}

/// `DimOfReshapeOp` (upstream's canonicalization pattern of the name)
pub struct DimOfReshapeOp;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for DimOfReshapeOp {
    const NAME: &'static str = "DimOfReshapeOp";

    fn matches(op: &O) -> bool {
        Contains::<tensor::DimOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(r) = def_of::<O, tensor::ReshapeOp<'a>>(b, b.operand(op, 0)) else { return false };
        let (shape, i) = (b.operand(r, 1), b.operand(op, 1));
        let elem = b.value_type(shape).element_type().clone();
        let parts = tensor::ExtractOpParts { tensor: shape, indices: vec![i], tensor_ty: b.value_type(shape).clone(), indices_ty: Type::Index, result: elem.clone() };
        rw.set_after(op);
        let mut v = rw.put(tensor::ExtractOp::default(), tensor::ExtractOp::state(parts, Vec::new(), None));
        if elem != Type::Index {
            let parts = arith::IndexCastParts { input: v, in_ty: elem, out: Type::Index };
            v = rw.put(arith::IndexCast::default(), arith::IndexCast::state(parts, Vec::new(), None));
        }
        rw.replace_op(op, &[v]);
        true
    }
}

/// `FoldEmptyTensorWithDimOp` (upstream's canonicalization pattern of the name)
pub struct FoldEmptyTensorWithDimOp;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for FoldEmptyTensorWithDimOp {
    const NAME: &'static str = "FoldEmptyTensorWithDimOp";

    fn matches(op: &O) -> bool {
        Contains::<tensor::DimOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(i) = ofr_int(b, Ofr::V(b.operand(op, 1))) else { return false };
        let Some(e) = def_of::<O, tensor::EmptyOp<'a>>(b, b.operand(op, 0)) else { return false };
        let dims = result_ty(b, e).dims().unwrap_or_default();
        if i < 0 || i as usize >= dims.len() || dims[i as usize] != Dim::DYNAMIC {
            return false;
        }
        let k = dims[..i as usize].iter().filter(|d| **d == Dim::DYNAMIC).count();
        let v = b.operand(e, k);
        rw.replace_op(op, &[v]);
        true
    }
}
