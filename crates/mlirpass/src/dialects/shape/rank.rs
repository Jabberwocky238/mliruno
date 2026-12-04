//! `shape.rank`: its canonicalization patterns (upstream `ShapeCanonicalization.td`, `Shape.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, ShapedKind, Type};
use mlirformat::{arith, shape};

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ShapeRegistry<'a>> Canonicalize<'a, O> for shape::RankOp<'a> {
    type Patterns = (RankShapeOf, ());
}

impl<'a, O: ShapeRegistry<'a> + Contains<shape::RankOp<'a>>> Fold<'a, O> for shape::RankOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, ShapeFold::Rank)
    }
}

// ---- canonicalization patterns ----

/// `RankShapeOf` (upstream's canonicalization pattern of the name)
pub struct RankShapeOf;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for RankShapeOf {
    const NAME: &'static str = "RankShapeOf";

    fn matches(op: &O) -> bool {
        Contains::<shape::RankOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(s) = def_of::<O, shape::ShapeOfOp<'a>>(b, b.operand(op, 0)) else { return false };
        let arg = b.value_type(b.operand(s, 0));
        let (Type::Shaped(st), Some(d)) = (arg, arg.dims()) else { return false };
        if st.kind != ShapedKind::Tensor {
            return false;
        }
        let rank = Shp::index(d.len() as i64);
        let rt = b.value_type(b.result(op, 0)).clone();
        match &rt {
            Type::Index => replace_by(rw, op, (arith::Constant { value: rank, ..Default::default() }, arith::Constant::state(arith::ConstantParts { result: rt }, Vec::new(), None))),
            t if Shp::is(t, "size") => replace_by(rw, op, (shape::ConstSizeOp { value: rank, ..Default::default() }, shape::ConstSizeOp::state(shape::ConstSizeOpParts { result: rt }, Vec::new(), None))),
            _ => return false,
        };
        true
    }
}
