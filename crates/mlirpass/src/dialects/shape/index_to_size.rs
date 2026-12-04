//! `shape.index_to_size`: its canonicalization patterns (upstream `ShapeCanonicalization.td`, `Shape.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::shape;

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ShapeRegistry<'a>> Canonicalize<'a, O> for shape::IndexToSizeOp<'a> {
    type Patterns = (SizeToIndexToSize, ());
}

impl<'a, O: ShapeRegistry<'a> + Contains<shape::IndexToSizeOp<'a>>> Fold<'a, O> for shape::IndexToSizeOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, ShapeFold::IndexToSize)
    }
}

// ---- canonicalization patterns ----

/// `SizeToIndexToSize` (upstream's canonicalization pattern of the name)
pub struct SizeToIndexToSize;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for SizeToIndexToSize {
    const NAME: &'static str = "SizeToIndexToSize";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<shape::IndexToSizeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(inner) = def_of::<O, shape::SizeToIndexOp<'a>>(b, b.operand(op, 0)) else { return false };
        let v = b.operand(inner, 0);
        rw.replace_op(op, &[v]);
        true
    }
}
