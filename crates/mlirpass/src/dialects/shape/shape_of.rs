//! `shape.shape_of`: its canonicalization patterns (upstream `ShapeCanonicalization.td`, `Shape.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, Dim, OpId, ShapedKind, Type};
use mlirformat::{arith, shape, tensor};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: ShapeRegistry<'a>> Canonicalize<'a, O> for shape::ShapeOfOp<'a> {
    type Patterns = (ShapeOfFromReshape, (ShapeOfOpToConstShape, ()));
}

// ---- canonicalization patterns ----

/// `ShapeOfFromReshape` (upstream's canonicalization pattern of the name)
pub struct ShapeOfFromReshape;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for ShapeOfFromReshape {
    const NAME: &'static str = "ShapeOfFromReshape";

    fn matches(op: &O) -> bool {
        Contains::<shape::ShapeOfOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(r) = def_of::<O, tensor::ReshapeOp<'a>>(b, b.operand(op, 0)) else { return false };
        let ty = b.value_type(b.result(op, 0)).clone();
        if !matches!(&ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor) {
            return false;
        }
        let mut shape = b.operand(r, 1);
        let st = b.value_type(shape).clone();
        if st != ty {
            rw.set_before(op);
            if st.element_type() == ty.element_type() {
                shape = put(rw, (tensor::CastOp { ..Default::default() }, tensor::CastOp::state(tensor::CastOpParts { source: shape, source_ty: st, dest: ty }, Vec::new(), None)));
            } else if !Shp::extent_tensor(&st) {
                shape = put(rw, (arith::IndexCast { ..Default::default() }, arith::IndexCast::state(arith::IndexCastParts { input: shape, in_ty: st, out: ty }, Vec::new(), None)));
            }
        }
        rw.replace_op(op, &[shape]);
        true
    }
}

/// `ShapeOfOpToConstShape` (upstream's canonicalization pattern of the name)
pub struct ShapeOfOpToConstShape;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for ShapeOfOpToConstShape {
    const NAME: &'static str = "ShapeOfOpToConstShape";

    fn matches(op: &O) -> bool {
        Contains::<shape::ShapeOfOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let arg = b.value_type(b.operand(op, 0));
        let Some(d) = arg.dims().filter(|d| !d.contains(&Dim::DYNAMIC)) else { return false };
        let ty = b.value_type(b.result(op, 0)).clone();
        rw.set_before(op);
        let ct = if Shp::is(&ty, "shape") { ty.clone() } else { Type::tensor(&[d.len() as i64], Type::Index) };
        let mut c = put(rw, (shape::ConstShapeOp { shape: Shp::index_tensor(&d), ..Default::default() }, shape::ConstShapeOp::state(shape::ConstShapeOpParts { result: ct.clone() }, Vec::new(), None)));
        if ct != ty {
            c = put(rw, (tensor::CastOp { ..Default::default() }, tensor::CastOp::state(tensor::CastOpParts { source: c, source_ty: ct, dest: ty }, Vec::new(), None)));
        }
        rw.replace_op(op, &[c]);
        true
    }
}
