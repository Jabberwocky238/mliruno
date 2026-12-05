//! `tensor.extract`: its fold and canonicalization patterns (upstream `TensorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, Type, SSA};
use mlirformat::{arith, tensor};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Fold<'a, O> for tensor::ExtractOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(TensorFold::Extract)
    }
}

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::ExtractOp<'a> {
    type Patterns = (ExtractFromTensorCast, (ExtractElementFromIndexCast, (ExtractFromTensorGenerate, ())));
}

/// `ExtractFromTensorCast` (upstream's canonicalization pattern of the name)
pub struct ExtractFromTensorCast;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ExtractFromTensorCast {
    const NAME: &'static str = "ExtractFromTensorCast";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(cast) = def_of::<O, tensor::CastOp<'a>>(b, b.operand(op, 0)) else { return false };
        let src = b.operand(cast, 0);
        if Tn::ranked(b.value_type(src)).is_none() {
            return false;
        }
        rw.modify(op, |b| b.set_operand(op, 0, src));
        true
    }
}

/// `ExtractElementFromIndexCast` (upstream's canonicalization pattern of the name)
pub struct ExtractElementFromIndexCast;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ExtractElementFromIndexCast {
    const NAME: &'static str = "ExtractElementFromIndexCast";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(ic) = def_of::<O, arith::IndexCast<'a>>(b, b.operand(op, 0)) else { return false };
        let input = b.operand(ic, 0);
        let elem = b.value_type(input).element_type().clone();
        let ty = result_ty(b, op);
        let parts = tensor::ExtractOpParts { tensor: input, indices: b.operands(op)[1..].to_vec(), tensor_ty: b.value_type(input).clone(), indices_ty: Type::Index, result: elem.clone() };
        rw.set_before(op);
        let e = rw.put(tensor::ExtractOp::default(), tensor::ExtractOp::state(parts, Vec::new(), None));
        let parts = arith::IndexCastParts { input: e, in_ty: elem, out: ty };
        rw.replace_with(op, arith::IndexCast::default(), arith::IndexCast::state(parts, Vec::new(), None));
        true
    }
}

/// `ExtractFromTensorGenerate` (upstream's canonicalization pattern of the name)
pub struct ExtractFromTensorGenerate;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ExtractFromTensorGenerate {
    const NAME: &'static str = "ExtractFromTensorGenerate";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(g) = def_of::<O, tensor::GenerateOp<'a>>(b, b.operand(op, 0)) else { return false };
        if !crate::analysis::has_no_effect(b, g) {
            return false;
        }
        let block = b.blocks(b.region(g, 0))[0];
        let mut map = mlircontext::Mapping::new();
        for (a, i) in b.args(block).iter().zip(&b.operands(op)[1..]) {
            map.map_value(*a, *i);
        }
        let body: Vec<OpId> = b.block_ops(block).collect();
        let Some((last, rest)) = body.split_last() else { return false };
        let yielded = b.operand(*last, 0);
        rw.set_before(op);
        for o in rest {
            rw.clone_op(*o, &mut map);
        }
        rw.replace_op(op, &[map.value(yielded)]);
        true
    }
}
