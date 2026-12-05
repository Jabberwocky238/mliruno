//! `vector.gather`: its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, ShapedKind, Type, ValueId};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::GatherOp<'a> {
    type Patterns = (GatherFolder, (FoldContiguousGather, ()));
}

// ---- canonicalization patterns ----

/// `GatherFolder` (upstream's canonicalization pattern of the name)
pub struct GatherFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for GatherFolder {
    const NAME: &'static str = "GatherFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::GatherOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let n = b.operands(op).to_vec().len();
        if b.mask_format(b.operands(op).to_vec()[n - 2]) != Some(false) {
            return false;
        }
        let p = b.operands(op).to_vec()[n - 1];
        rw.replace_op(op, &[p]);
        true
    }
}

/// `FoldContiguousGather` (upstream's canonicalization pattern of the name)
pub struct FoldContiguousGather;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldContiguousGather {
    const NAME: &'static str = "FoldContiguousGather";

    fn matches(op: &O) -> bool {
        Contains::<vector::GatherOp<'a>>::as_op(op).is_some()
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
        let rt = b.result_ty(op);
        { let o_: &[ValueId] = &operands; { let new__ = (vector::MaskedLoadOp { ..Default::default() }, vector::MaskedLoadOp::state(vector::MaskedLoadOpParts { base: o_[0], indices: o_[1..o_.len() - 2].to_vec(), mask: o_[o_.len() - 2], pass_thru: o_[o_.len() - 1], base_ty: rw.ssa().value_type(o_[0]).clone(), indices_ty: Type::Index, mask_ty: rw.ssa().value_type(o_[o_.len() - 2]).clone(), pass_thru_ty: rw.ssa().value_type(o_[o_.len() - 1]).clone(), result: rt }, Vec::new(), None)); replace_by(rw, op, new__) } };
        true
    }
}
