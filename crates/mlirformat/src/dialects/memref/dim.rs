#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.dim`: dimension index operation
///
/// The `dim` operation takes a memref and a dimension operand of type `index`.
/// It returns the size of the requested dimension of the given memref.
/// If the dimension index is out of bounds the behavior is undefined.
///
/// The specified memref type is that of the first operand.
///
/// Example:
///
/// ```mlir
/// // Always returns 4, can be constant folded:
/// %c0 = arith.constant 0 : index
/// %x = memref.dim %A, %c0 : memref<4 x ? x f32>
///
/// // Returns the dynamic dimension of %A.
/// %c1 = arith.constant 1 : index
/// %y = memref.dim %A, %c1 : memref<4 x ? x f32>
///
/// // Equivalent generic form:
/// %x = "memref.dim"(%A, %c0) : (memref<4 x ? x f32>, index) -> index
/// %y = "memref.dim"(%A, %c1) : (memref<4 x ? x f32>, index) -> index
/// ```
#[mlir::op("memref.dim", asm_name = "dim", format = "attr-dict $source `,` $index `:` type($source)", results(result), traits(ConditionallySpeculatable, MemRefsNormalizable), effects(), kinds(operands = [K::Any, K::Index], results = [K::Index]))]
pub struct DimOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub index_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
