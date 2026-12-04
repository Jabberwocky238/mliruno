#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.coalesce_nested`: Coalesces nested loops including imperfectly nested ones
///
/// Given a loop, collects all nested loops (including imperfectly nested
/// loops with operations between them) and coalesces them directly using
/// coalesceLoops.
///
/// #### Return modes
///
/// The return handle points to the coalesced loop.
#[mlir::op("transform.loop.coalesce_nested", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct LoopCoalesceNestedOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
