//! `memref.expand_shape`: its fold and canonicalization patterns (upstream `MemRefOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, Dim, OpId, Type, SSA};
use mlirformat::{memref, Ofr};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Fold<'a, O> for memref::ExpandShapeOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op }.fold(MemrefFold::ExpandShape)
    }
}

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::ExpandShapeOp<'a> {
    type Patterns = (ComposeExpandOfExpand<MemrefShapes>, (ComposeExpandOfCollapse<MemrefShapes>, (ExpandShapeOpMemRefCastFolder, ())));
}

/// `ExpandShapeOpMemRefCastFolder` (upstream's canonicalization pattern of the name)
pub struct ExpandShapeOpMemRefCastFolder;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for ExpandShapeOpMemRefCastFolder {
    const NAME: &'static str = "ExpandShapeOpMemRefCastFolder";

    fn matches(op: &O) -> bool {
        Contains::<memref::ExpandShapeOp<'a>>::as_op(op).is_some()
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
        let mut shape = mixed_output_shape(b, op);
        for o in shape.iter_mut() {
            if let Some(c) = ofr_int(b, *o) {
                *o = Ofr::C(c);
            }
        }
        let r = reassociation(b, op);
        let src_dims = st.shape.clone().unwrap_or_default();
        let mut at = 0;
        for (g, d) in r.iter().zip(&src_dims) {
            let dynamic = shape[at..at + g.len()].iter().any(|o| matches!(o, Ofr::V(_)));
            if dynamic != matches!(d, Dim::Dynamic) {
                return false;
            }
            at += g.len();
        }
        let dims = shape.iter().map(|o| if let Ofr::C(n) = o { Dim::Static(*n) } else { Dim::Dynamic }).collect();
        let ty = with_shape(st, dims);
        let rt = result_ty(b, op);
        if ty == rt {
            rw.modify(op, |b| b.set_operand(op, 0, from));
        } else {
            // the expand made before `op` (MemrefShapes::expand replaces an op: give it `op`, then cast)
            let Some(e) = b.get::<memref::ExpandShapeOp<'a>>(op).cloned() else { return false };
            let (output_shape, static_output_shape) = super::super::_slice::ofr_parts(&shape);
            let parts = memref::ExpandShapeOpParts { src: from, output_shape, src_ty: b.value_type(from).clone(), output_shape_ty: Type::Index, result: ty };
            rw.set_before(op);
            let new = rw.put(memref::ExpandShapeOp { static_output_shape, ..e }, memref::ExpandShapeOp::state(parts, Vec::new(), None));
            replace_by_cast(rw, op, new, rt);
        }
        true
    }
}
