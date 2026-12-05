//! `bufferization.clone`: its fold and canonicalization pattern (upstream `CloneOp::fold`,
//! `CloneOp::getCanonicalizationPatterns`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, SSA};
use mlirformat::{bufferization, memref};

use super::_canonicalize::{def_of, BufferizationRegistry};
use crate::analysis::memref_cast_foldable;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

/// Its operand a foldable `memref.cast`: the cast's source (upstream `memref::foldMemRefCast`)
impl<'a, O: BufferizationRegistry<'a>> Fold<'a, O> for bufferization::CloneOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        let mut changes = Vec::new();
        for (i, v) in ssa.operands(op).iter().enumerate() {
            if let Some(c) = def_of::<O, memref::CastOp<'a>>(ssa, *v) {
                let src = ssa.operand(c, 0);
                if memref_cast_foldable(ssa.value_type(src), ssa.value_type(*v)) {
                    changes.push((i, src));
                }
            }
        }
        if changes.is_empty() {
            return FoldResult::Failed;
        }
        for (i, v) in changes {
            ssa.set_operand(op, i, v);
        }
        FoldResult::InPlace
    }
}

impl<'a, O: BufferizationRegistry<'a>> Canonicalize<'a, O> for bufferization::CloneOp<'a> {
    type Patterns = (SimplifyClones, ());
}

/// A clone of no use goes. TODO (phase 4): the rest of upstream `SimplifyClones` (a clone whose
/// source or copy is freed in its block the source) reads the view source of
/// `ViewLikeOpInterface`, which mlirformat does not implement yet
pub struct SimplifyClones;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for SimplifyClones {
    const NAME: &'static str = "SimplifyClones";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::CloneOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if !b.uses(b.result(op, 0)).is_empty() {
            return false;
        }
        rw.erase_op(op);
        true
    }
}
