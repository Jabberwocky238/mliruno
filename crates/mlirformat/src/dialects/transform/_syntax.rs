#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Read;
use super::*;

// ---- from transform_ops.rs ----

pub(super) const YIELD_COUNT: &str = "expected terminator to have as many operands as the parent op has results";

/// The last op of region `r`'s first block, and that block's argument count
pub(super) fn body<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, r: usize) -> Option<(Option<mlircontext::OpId>, usize)> {
    let b = *ssa.blocks(*ssa.regions(op).get(r)?).first()?;
    Some((ssa.last_op(b), ssa.args(b).len()))
}
