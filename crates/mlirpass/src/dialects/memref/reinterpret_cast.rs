//! `memref.reinterpret_cast`: its fold and canonicalization patterns (upstream `MemRefOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, Dim, OpId, Type, SSA};
use mlirformat::{memref, Ofr};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Fold<'a, O> for memref::ReinterpretCastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op }.fold(MemrefFold::ReinterpretCast)
    }
}

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::ReinterpretCastOp<'a> {
    type Patterns = (ReinterpretCastOpExtractStridedMetadataFolder, (ReinterpretCastOpConstantFolder, ()));
}

/// `ReinterpretCastOpExtractStridedMetadataFolder` (upstream's canonicalization pattern of the name)
pub struct ReinterpretCastOpExtractStridedMetadataFolder;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for ReinterpretCastOpExtractStridedMetadataFolder {
    const NAME: &'static str = "ReinterpretCastOpExtractStridedMetadataFolder";

    fn matches(op: &O) -> bool {
        Contains::<memref::ReinterpretCastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(meta) = def_of::<O, memref::ExtractStridedMetadataOp<'a>>(b, b.operand(op, 0)) else { return false };
        let src = b.operand(meta, 0);
        let rank = b.results(meta).len().saturating_sub(2) / 2;
        let Some((sizes, strides, offset)) = ofr_statics(b.value_type(src)) else { return false };
        let r = b.results(meta);
        let mut mo = alloc::vec![Ofr::V(r[1])];
        let mut ms: Vec<Ofr> = r[2..2 + rank].iter().map(|v| Ofr::V(*v)).collect();
        let mut mt: Vec<Ofr> = r[2 + rank..].iter().map(|v| Ofr::V(*v)).collect();
        ofr_constify(b, &mut mo, &[offset]);
        ofr_constify(b, &mut ms, &sizes);
        ofr_constify(b, &mut mt, &strides);
        let Some([o, s, t]) = reinterpret_lists(b, op) else { return false };
        if (mt, ms, mo) != (t, s, o) {
            rw.modify(op, |b| b.set_operand(op, 0, src));
            return true;
        }
        let rt = result_ty(b, op);
        if *b.value_type(src) == rt {
            rw.replace_op(op, &[src]);
        } else {
            replace_by_cast(rw, op, src, rt);
        }
        true
    }
}

/// `ReinterpretCastOpConstantFolder` (upstream's canonicalization pattern of the name)
pub struct ReinterpretCastOpConstantFolder;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for ReinterpretCastOpConstantFolder {
    const NAME: &'static str = "ReinterpretCastOpConstantFolder";

    fn matches(op: &O) -> bool {
        Contains::<memref::ReinterpretCastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        use mlircontext::{Shaped, ShapedKind, StridedLayout};
        let b = rw.ssa();
        let Some(before) = slice_lists(b, op).map(|l| l.iter().flatten().filter(|o| matches!(o, Ofr::C(_))).count()) else { return false };
        let Some(lists) = reinterpret_lists(b, op) else { return false };
        if lists.iter().flatten().filter(|o| matches!(o, Ofr::C(_))).count() == before {
            return false;
        }
        let src = b.operand(op, 0);
        let Type::Shaped(st) = b.value_type(src) else { return false };
        let c = |o: &Ofr| if let Ofr::C(c) = o { *c } else { Dim::DYNAMIC };
        let layout = StridedLayout { strides: lists[2].iter().map(c).collect(), offset: c(&lists[0][0]) };
        let mut extras = alloc::vec![layout.into()];
        extras.extend(st.extras.iter().filter(|a| !a.is_layout()).cloned());
        let shape = lists[1].iter().map(|o| if let Ofr::C(n) = o { Dim::Static(*n) } else { Dim::Dynamic }).collect();
        let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(shape), elem: st.elem.clone(), extras }));
        let rt = result_ty(b, op);
        rw.set_before(op);
        let new = reinterpret_cast(rw, src, &lists, ty);
        replace_by_cast(rw, op, new, rt);
        true
    }
}
