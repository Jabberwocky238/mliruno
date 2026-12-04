#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Targeted rewrite of an tensor.insert_slice to linalg.copy.
/// This is useful to materialize copies explicitly before bufferization and
/// transform them, avoiding the need to rediscover them after bufferization.
///
/// If the insert_slice source is already a linalg.copy, only return the source
/// op (i.e. do not create an additional linalg.copy op).
///
/// #### Return modes:
///
/// The operation always succeeds and returns a handle to the relevant
/// linalg.copy op.
#[mlir::op("transform.structured.insert_slice_to_copy", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct InsertSliceToCopyOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
