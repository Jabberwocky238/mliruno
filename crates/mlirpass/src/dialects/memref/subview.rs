//! `memref.subview`: its fold and canonicalization patterns (upstream `MemRefOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, Dim, OpId, Type, SSA};
use mlirformat::{memref, Ofr};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Fold<'a, O> for memref::SubViewOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op }.fold(MemrefFold::Subview)
    }
}

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::SubViewOp<'a> {
    type Patterns = (SubViewConstantArguments, (SubViewOpMemRefCastFolder, (TrivialSubViewOpFolder, ())));
}

/// `SubViewConstantArguments` (upstream's canonicalization pattern of the name)
pub struct SubViewConstantArguments;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for SubViewConstantArguments {
    const NAME: &'static str = "SubViewConstantArguments";

    fn matches(op: &O) -> bool {
        Contains::<memref::SubViewOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some([mut o, mut s, mut t]) = slice_lists(b, op) else { return false };
        let sizes = s.clone();
        let changed = [ofr_fold_list(b, &mut o, true, false), ofr_fold_list(b, &mut s, true, false), ofr_fold_list(b, &mut t, false, false)];
        if !changed.contains(&true) {
            return false;
        }
        let src = b.operand(op, 0);
        let (Type::Shaped(st), rt) = (b.value_type(src).clone(), result_ty(b, op)) else { return false };
        let dims = |t: &Type<'_>| t.shape().map(|d| d.iter().map(|d| if let Dim::Static(n) = d { *n } else { Dim::DYNAMIC }).collect::<Vec<_>>()).unwrap_or_default();
        if !ofr_in_bounds(&dims(b.value_type(src)), &o, &s, &t) {
            return false;
        }
        let Some(ty) = ofr_subview_type(&st, &o, &s, &t, &ofr_dropped(&sizes, &dims(&rt))) else { return false };
        let lists = [o, s, t];
        rw.set_before(op);
        let new = subview(rw, src, &lists, ty);
        replace_by_cast(rw, op, new, rt);
        true
    }
}

/// `TrivialSubViewOpFolder` (upstream's canonicalization pattern of the name)
pub struct TrivialSubViewOpFolder;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for TrivialSubViewOpFolder {
    const NAME: &'static str = "TrivialSubViewOpFolder";

    fn matches(op: &O) -> bool {
        Contains::<memref::SubViewOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let src = b.operand(op, 0);
        let (st, rt) = (b.value_type(src).clone(), result_ty(b, op));
        let (Some(shape), Some(rshape)) = (st.shape(), rt.shape()) else { return false };
        let Some([o, s, t]) = slice_lists(b, op) else { return false };
        let trivial = shape.len() == rshape.len()
            && o.iter().all(|x| matches!(x, Ofr::C(0)))
            && t.iter().all(|x| matches!(x, Ofr::C(1)))
            && s.iter().zip(shape).all(|(x, d)| matches!((x, d), (Ofr::C(n), Dim::Static(m)) if n == m));
        if !trivial {
            return false;
        }
        if st == rt {
            rw.replace_op(op, &[src]);
        } else {
            replace_by_cast(rw, op, src, rt);
        }
        true
    }
}

/// `SubViewOpMemRefCastFolder` (upstream's canonicalization pattern of the name)
pub struct SubViewOpMemRefCastFolder;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for SubViewOpMemRefCastFolder {
    const NAME: &'static str = "SubViewOpMemRefCastFolder";

    fn matches(op: &O) -> bool {
        Contains::<memref::SubViewOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        use crate::analysis::memref_cast_foldable;
        let b = rw.ssa();
        if b.operands(op).iter().any(|v| ofr_int(b, Ofr::V(*v)).is_some()) {
            return false;
        }
        let Some(cast) = def_of::<O, memref::CastOp<'a>>(b, b.operand(op, 0)) else { return false };
        let (from, cur) = (b.operand(cast, 0), b.operand(op, 0));
        if !memref_cast_foldable(b.value_type(from), b.value_type(cur)) {
            return false;
        }
        let Type::Shaped(st) = b.value_type(from).clone() else { return false };
        let rt = result_ty(b, op);
        let Some(lists) = slice_lists(b, op) else { return false };
        let [o, s, t] = &lists;
        let dims = rt.shape().map(|d| d.iter().map(|d| if let Dim::Static(n) = d { *n } else { Dim::DYNAMIC }).collect::<Vec<_>>()).unwrap_or_default();
        let Some(ty) = ofr_subview_type(&st, o, s, t, &ofr_dropped(s, &dims)) else { return false };
        rw.set_before(op);
        let new = subview(rw, from, &lists, ty);
        replace_by_cast(rw, op, new, rt);
        true
    }
}
