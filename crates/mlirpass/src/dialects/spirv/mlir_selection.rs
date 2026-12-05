//! the spirv op of `mlir_selection.rs` in mlirformat: its canonicalization patterns (upstream `SPIRVCanonicalization.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId};
use mlirformat::spirv;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: SpirvRegistry<'a>> Canonicalize<'a, O> for spirv::SelectionOp<'a> {
    type Patterns = (ConvertSelectionOpToSelect, ());
}

// ---- canonicalization patterns ----

/// `ConvertSelectionOpToSelect` (upstream's canonicalization pattern of the name)
pub struct ConvertSelectionOpToSelect;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for ConvertSelectionOpToSelect {
    const NAME: &'static str = "ConvertSelectionOpToSelect";

    fn matches(op: &O) -> bool {
        Contains::<spirv::SelectionOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let region = b.region(op, 0);
        let blocks = b.blocks(region);
        if blocks.len() != 4 {
            return false;
        }
        let (header, merge) = (blocks[0], blocks[3]);
        let Some(br) = b.first_op(header).filter(|_| b.block_len(header) == 1) else { return false };
        if !b.is::<spirv::BranchConditionalOp<'a>>(br) {
            return false;
        }
        let [tb, fb] = b.successors(br)[..] else { return false };
        let arm = |blk: mlircontext::BlockId| {
            let (Some(store), Some(jump)) = (b.first_op(blk), b.last_op(blk)) else { return None };
            (b.block_len(blk) == 2 && b.is::<spirv::StoreOp<'a>>(store) && b.is::<spirv::BranchOp<'a>>(jump) && b.successors(jump).first() == Some(&merge)).then_some(store)
        };
        let (Some(ts), Some(fs)) = (arm(tb), arm(fb)) else { return false };
        let (ptr, tv, fv) = (b.operand(ts, 0), b.operand(ts, 1), b.operand(fs, 1));
        let ty = b.value_type(tv).clone();
        let (Some(store), Some(other)) = (b.get::<spirv::StoreOp<'a>>(ts).cloned(), b.get::<spirv::StoreOp<'a>>(fs)) else { return false };
        if ptr != b.operand(fs, 0) || store != *other || b.attrs(ts) != b.attrs(fs) || !scalar_or_vector(&ty) {
            return false;
        }
        let cond = b.operand(br, 0);
        let ptr_ty = b.value_type(ptr).clone();
        rw.set_before(op);
        let parts = spirv::SelectOpParts { condition: cond, true_value: tv, false_value: fv, condition_ty: rw.ssa().value_type(cond).clone(), result: ty.clone() };
        let sel = rw.put(spirv::SelectOp::default(), spirv::SelectOp::state(parts, Vec::new(), None));
        let parts = spirv::StoreOpParts { ptr, value: sel, ptr_ty, value_ty: ty };
        rw.create(store, spirv::StoreOp::state(parts, Vec::new(), None));
        rw.erase_op(op);
        true
    }
}
