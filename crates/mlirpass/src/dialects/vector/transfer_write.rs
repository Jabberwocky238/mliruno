//! `vector.transfer_write`: its fold (upstream `TransferWriteOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use mlircontext::{Contains, OpId, ShapedKind, Type, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::TransferWriteOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::TransferWrite)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::TransferWriteOp<'a> {
    type Patterns = (FoldWaw, ());
}

// ---- canonicalization patterns ----

/// `FoldWaw` (upstream's canonicalization pattern of the name)
pub struct FoldWaw;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldWaw {
    const NAME: &'static str = "FoldWaw";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransferWriteOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let base = b.operand(op, 1);
        if !matches!(b.value_type(base), Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some()) {
            return false;
        }
        let mut target = op;
        let mut w = b.def_of::<vector::TransferWriteOp<'a>>(base);
        while let Some(def) = w {
            let same = b.transfer_indices(def) == b.transfer_indices(op) && b.transfer_mask(def) == b.transfer_mask(op) && b.operand_ty(def, 0) == b.operand_ty(op, 0) && b.prop(def, "permutation_map") == b.prop(op, "permutation_map");
            if same {
                let nb = b.operand(def, 1);
                rw.modify(target, |b| b.set_operand(target, 1, nb));
                return true;
            }
            if !b.disjoint_transfers(def, op) || b.uses(b.result(def, 0)).len() != 1 {
                break;
            }
            target = def;
            w = b.def_of::<vector::TransferWriteOp<'a>>(b.operand(def, 1));
        }
        false
    }
}
