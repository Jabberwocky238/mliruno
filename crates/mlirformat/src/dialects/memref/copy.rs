#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Copies the data from the source to the destination memref.
///
/// Usage:
///
/// ```mlir
/// memref.copy %arg0, %arg1 : memref<?xf32> to memref<?xf32>
/// ```
///
/// Source and destination are expected to have the same element type and shape.
/// Otherwise, the result is undefined. They may have different layouts.
#[mlir::op("memref.copy", format = "$source `,` $target attr-dict `:` type($source) `to` type($target)", traits(SameOperandsElementType, SameOperandsShape), effects(read(operand = 0), write(operand = 1)), kinds(operands = [K::MemRef, K::MemRef]))]
pub struct CopyOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(target_ty)]
    pub target: ValueId,
    pub source_ty: Type<'a>,
    pub target_ty: Type<'a>,
}
