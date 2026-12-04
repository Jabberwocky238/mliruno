#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Hoist vector.extract / vector.broadcasts pairs out of immediately
/// enclosing scf::ForOp iteratively.
///
/// #### Return modes:
///
/// The operation always succeeds and returns a handle to the transformed
/// function op.
#[mlir::op("transform.structured.hoist_redundant_vector_broadcasts", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct HoistRedundantVectorBroadcastsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
