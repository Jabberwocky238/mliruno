//! `memref.view`: its fold and canonicalization patterns (upstream `MemRefOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, Dim, OpId, Type, SSA};
use mlirformat::{memref, Ofr};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Fold<'a, O> for memref::ViewOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op }.fold(MemrefFold::View)
    }
}

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::ViewOp<'a> {
    type Patterns = (ViewOpShapeFolder, (ViewOpMemrefCastFolder, ()));
}

/// `ViewOpShapeFolder` (upstream's canonicalization pattern of the name)
pub struct ViewOpShapeFolder;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for ViewOpShapeFolder {
    const NAME: &'static str = "ViewOpShapeFolder";

    fn matches(op: &O) -> bool {
        Contains::<memref::ViewOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let rt = result_ty(b, op);
        let Type::Shaped(s) = &rt else { return false };
        let sizes = &b.operands(op)[2..];
        let mut next = sizes.iter();
        let mut dynamic = Vec::new();
        let Some(dims) = s.shape.as_ref() else { return false };
        let shape: Vec<Dim> = dims
            .iter()
            .map(|d| match d {
                Dim::Dynamic => {
                    let v = *next.next().expect("a size per dynamic dim");
                    match ofr_int(b, Ofr::V(v)).filter(|c| *c >= 0) {
                        Some(c) => Dim::Static(c),
                        None => {
                            dynamic.push(v);
                            Dim::Dynamic
                        }
                    }
                }
                d => d.clone(),
            })
            .collect();
        if dynamic.len() == sizes.len() {
            return false;
        }
        let ty = with_shape(s, shape);
        let (source, byte_shift) = (b.operand(op, 0), b.operand(op, 1));
        let parts = memref::ViewOpParts { source, byte_shift, sizes: dynamic, source_ty: b.value_type(source).clone(), byte_shift_ty: Type::Index, sizes_ty: Type::Index, result: ty };
        rw.set_before(op);
        let new = rw.put(memref::ViewOp::default(), memref::ViewOp::state(parts, Vec::new(), None));
        replace_by_cast(rw, op, new, rt);
        true
    }
}

/// `ViewOpMemrefCastFolder` (upstream's canonicalization pattern of the name)
pub struct ViewOpMemrefCastFolder;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for ViewOpMemrefCastFolder {
    const NAME: &'static str = "ViewOpMemrefCastFolder";

    fn matches(op: &O) -> bool {
        Contains::<memref::ViewOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(c) = def_of::<O, memref::CastOp<'a>>(b, b.operand(op, 0)) else { return false };
        let source = b.operand(c, 0);
        rw.modify(op, |b| b.set_operand(op, 0, source));
        true
    }
}
