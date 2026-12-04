#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `bufferization.clone`: clone a memref
///
/// Clones the data in the input view into an implicitly defined output view.
///
/// Usage:
///
/// ```mlir
/// %arg1 = bufferization.clone %arg0 : memref<?xf32> to memref<?xf32>
/// ```
///
/// Valid implementations of this operation may alias the input and output
/// views or create an actual copy. Mutating the source or result
/// of the clone operation after the clone operation thus leads to undefined
/// behavior.
#[mlir::op("bufferization.clone", format = "$input attr-dict `:` type($input) `to` type($output)", results(output), effects(read(operand = 0), write(result = 0), alloc(result = 0)), kinds(operands = [K::MemRef]))]
pub struct CloneOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
