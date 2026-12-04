#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.coalesce`: Coalesces the perfect loop nest enclosed by a given loop
///
/// Given a perfect loop nest identified by the outermost loop,
/// perform loop coalescing in a bottom-up one-by-one manner.
///
/// #### Return modes
///
/// The return handle points to the coalesced loop if coalescing happens, or
/// the given input loop if coalescing does not happen.
#[mlir::op("transform.loop.coalesce", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct LoopCoalesceOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
