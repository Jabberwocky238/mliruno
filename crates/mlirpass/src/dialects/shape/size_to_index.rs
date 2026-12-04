//! `shape.size_to_index`: its canonicalization patterns (upstream `ShapeCanonicalization.td`, `Shape.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::shape;

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ShapeRegistry<'a>> Canonicalize<'a, O> for shape::SizeToIndexOp<'a> {
    type Patterns = (IndexToSizeToIndex, ());
}

impl<'a, O: ShapeRegistry<'a> + Contains<shape::SizeToIndexOp<'a>>> Fold<'a, O> for shape::SizeToIndexOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, ShapeFold::SizeToIndex)
    }
}

// ---- canonicalization patterns ----

/// `IndexToSizeToIndex` (upstream's canonicalization pattern of the name)
pub struct IndexToSizeToIndex;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for IndexToSizeToIndex {
    const NAME: &'static str = "IndexToSizeToIndex";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<shape::SizeToIndexOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(inner) = def_of::<O, shape::IndexToSizeOp<'a>>(b, b.operand(op, 0)) else { return false };
        let v = b.operand(inner, 0);
        rw.replace_op(op, &[v]);
        true
    }
}
