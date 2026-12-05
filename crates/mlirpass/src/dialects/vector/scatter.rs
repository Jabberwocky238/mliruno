//! `vector.scatter`: its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, ShapedKind, Type, ValueId};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::ScatterOp<'a> {
    type Patterns = (ScatterFolder, (FoldContiguousScatter, ()));
}

// ---- canonicalization patterns ----

/// `ScatterFolder` (upstream's canonicalization pattern of the name)
pub struct ScatterFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ScatterFolder {
    const NAME: &'static str = "ScatterFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::ScatterOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let base = b.operand(op, 0);
        let memref = matches!(b.value_type(base), Type::Shaped(s) if s.kind == ShapedKind::MemRef);
        let tensor = matches!(b.value_type(base), Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some());
        if !memref && !tensor {
            return false;
        }
        let n = b.operands(op).to_vec().len();
        if b.mask_format(b.operands(op).to_vec()[n - 2]) != Some(false) {
            return false;
        }
        if memref {
            rw.erase_op(op);
        } else {
            rw.replace_op(op, &[base]);
        }
        true
    }
}

/// `FoldContiguousScatter` (upstream's canonicalization pattern of the name)
pub struct FoldContiguousScatter;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldContiguousScatter {
    const NAME: &'static str = "FoldContiguousScatter";

    fn matches(op: &O) -> bool {
        Contains::<vector::ScatterOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let base = b.operand(op, 0);
        if !matches!(b.value_type(base), Type::Shaped(s) if s.kind == ShapedKind::MemRef) {
            return false;
        }
        let n = b.operands(op).to_vec().len();
        if !zero_based_seq(b, b.operands(op).to_vec()[n - 3]) {
            return false;
        }
        let mut operands = b.operands(op).to_vec()[..n - 3].to_vec();
        operands.extend(&b.operands(op)[n - 2..]);
        { let o_: &[ValueId] = &operands; { let new__ = (vector::MaskedStoreOp { ..Default::default() }, vector::MaskedStoreOp::state(vector::MaskedStoreOpParts { base: o_[0], indices: o_[1..o_.len() - 2].to_vec(), mask: o_[o_.len() - 2], value_to_store: o_[o_.len() - 1], base_ty: rw.ssa().value_type(o_[0]).clone(), indices_ty: Type::Index, mask_ty: rw.ssa().value_type(o_[o_.len() - 2]).clone(), value_to_store_ty: rw.ssa().value_type(o_[o_.len() - 1]).clone() }, Vec::new(), None)); replace_by(rw, op, new__) } };
        true
    }
}
