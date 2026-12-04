#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Targeted rewrite of a linalg.copy on memrefs to a memref.copy.
/// This is useful when bufferizing copies to a linalg.copy, later applying some
/// transformations, and then rewriting the copy into a memref.copy.
/// If the element types of the source and destination differ, or if the source
/// is a scalar, the transform produces a silenceable failure.
#[mlir::op("transform.structured.linalg_copy_to_memref", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct LinalgCopyToMemrefOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
