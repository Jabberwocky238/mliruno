//! `memref.dim`: its fold and canonicalization pattern (upstream `MemRefOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, Type, SSA};
use mlirformat::memref;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Fold<'a, O> for memref::DimOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op }.fold(MemrefFold::Dim)
    }
}

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::DimOp<'a> {
    type Patterns = (DimOfMemRefReshape, ());
}

/// `DimOfMemRefReshape` (upstream's canonicalization pattern of the name)
pub struct DimOfMemRefReshape;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for DimOfMemRefReshape {
    const NAME: &'static str = "DimOfMemRefReshape";

    fn matches(op: &O) -> bool {
        Contains::<memref::DimOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        use mlircontext::Def;
        let b = rw.ssa();
        let Some(reshape) = def_of::<O, memref::ReshapeOp<'a>>(b, b.operand(op, 0)) else { return false };
        let idx = b.operand(op, 1);
        let rblock = b.parent_block(reshape);
        let idx_block = match b.def(idx) {
            Def::Result(d, _) => b.parent_block(d),
            Def::Arg(blk, _) => Some(blk),
            Def::Forward => return false,
        };
        if idx_block == rblock {
            if let Some(d) = b.defining_op(idx)
                && b.is_before(reshape, d)
            {
                return false;
            }
        } else if b.parent_block(op) != rblock {
            // the index must be defined in a region enclosing the reshape's
            let (Some(ib), Some(rb)) = (idx_block, rblock) else { return false };
            let (Some(ir), Some(mut r)) = (b.block_parent(ib), b.block_parent(rb)) else { return false };
            let mut ancestor = false;
            while let Some(up) = b.region_parent(r).and_then(|o| b.parent_block(o)).and_then(|blk| b.block_parent(blk)) {
                if up == ir {
                    ancestor = true;
                    break;
                }
                r = up;
            }
            if !ancestor {
                return false;
            }
        }
        let shape = b.operand(reshape, 1);
        let elem = b.value_type(shape).element_type().clone();
        let ty = result_ty(b, op);
        let shape_ty = b.value_type(shape).clone();
        rw.set_after(reshape);
        let parts = memref::LoadOpParts { memref: shape, indices: alloc::vec![idx], memref_ty: shape_ty, indices_ty: Type::Index, result: elem.clone() };
        let mut v = rw.put(memref::LoadOp::default(), memref::LoadOp::state(parts, Vec::new(), None));
        if elem != ty {
            let parts = mlirformat::arith::IndexCastParts { input: v, in_ty: elem, out: ty };
            v = rw.put(mlirformat::arith::IndexCast::default(), mlirformat::arith::IndexCast::state(parts, Vec::new(), None));
        }
        rw.replace_op(op, &[v]);
        true
    }
}
