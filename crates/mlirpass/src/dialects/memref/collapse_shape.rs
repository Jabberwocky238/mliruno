//! `memref.collapse_shape`: its fold and canonicalization patterns (upstream `MemRefOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, Dim, OpId, Type, SSA};
use mlirformat::memref;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Fold<'a, O> for memref::CollapseShapeOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op }.fold(MemrefFold::CollapseShape)
    }
}

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::CollapseShapeOp<'a> {
    type Patterns = (ComposeCollapseOfCollapse<MemrefShapes>, (ComposeCollapseOfExpand<MemrefShapes>, (CollapseShapeOpMemRefCastFolder, ())));
}

/// `CollapseShapeOpMemRefCastFolder` (upstream's canonicalization pattern of the name)
pub struct CollapseShapeOpMemRefCastFolder;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for CollapseShapeOpMemRefCastFolder {
    const NAME: &'static str = "CollapseShapeOpMemRefCastFolder";

    fn matches(op: &O) -> bool {
        Contains::<memref::CollapseShapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        use crate::analysis::{memref_cast_foldable, MemrefLayout};
        let b = rw.ssa();
        let Some(cast) = def_of::<O, memref::CastOp<'a>>(b, b.operand(op, 0)) else { return false };
        let (from, cur) = (b.operand(cast, 0), b.operand(op, 0));
        if !memref_cast_foldable(b.value_type(from), b.value_type(cur)) {
            return false;
        }
        let Type::Shaped(st) = b.value_type(from) else { return false };
        if !st.identity_layout() {
            return false;
        }
        let r = reassociation(b, op);
        let dims: Vec<Dim> = st.shape.clone().unwrap_or_default();
        let mut at = 0;
        let mut shape = Vec::new();
        for g in &r {
            let band = &dims[at..at + g.len()];
            shape.push(if band.iter().any(|d| !matches!(d, Dim::Static(_))) { Dim::Dynamic } else { Dim::Static(band.iter().map(|d| if let Dim::Static(n) = d { *n } else { 1 }).product()) });
            at += g.len();
        }
        let ty = with_shape(st, shape);
        let rt = result_ty(b, op);
        if ty == rt {
            rw.modify(op, |b| b.set_operand(op, 0, from));
        } else {
            let Some(c) = b.get::<memref::CollapseShapeOp<'a>>(op).cloned() else { return false };
            let parts = memref::CollapseShapeOpParts { src: from, src_ty: b.value_type(from).clone(), result: ty };
            rw.set_before(op);
            let new = rw.put(c, memref::CollapseShapeOp::state(parts, Vec::new(), None));
            replace_by_cast(rw, op, new, rt);
        }
        true
    }
}
