//! the spirv op of `select.rs` in mlirformat: its fold (upstream `SelectOp::fold`, in `_canonicalize.rs` with the other spirv ops'); its GL canonicalization pattern (upstream `SPIRVGLCanonicalization.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::spirv;

use super::_canonicalize::*;
use crate::rewrite::{Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: SpirvRegistry<'a>> Fold<'a, O> for spirv::SelectOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(SpirvFold::Select)
    }
}

// ---- canonicalization patterns ----

/// `ConvertComparisonIntoClamp` (upstream's GL canonicalization pattern of the name): only in
/// `spirv-canonicalize-gl`, not among the op's canonicalization patterns
pub struct ConvertComparisonIntoClamp;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for ConvertComparisonIntoClamp {
    const NAME: &'static str = "ConvertComparisonIntoClamp";
    const BENEFIT: u16 = 4;

    fn matches(op: &O) -> bool {
        Contains::<spirv::SelectOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        clamp(rw, op)
    }
}
