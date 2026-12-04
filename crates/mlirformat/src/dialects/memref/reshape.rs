#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.reshape`: memref reshape operation
///
/// The `reshape` operation converts a memref from one type to an
/// equivalent type with a provided shape. The data is never copied or
/// modified. The source and destination types are compatible if both have the
/// same element type, same number of elements, address space and identity
/// layout map. The following combinations are possible:
///
/// a. Source type is ranked or unranked. Shape argument has static size.
/// Result type is ranked.
///
/// ```mlir
/// // Reshape statically-shaped memref.
/// %dst = memref.reshape %src(%shape)
///          : (memref<4x1xf32>, memref<1xi32>) -> memref<4xf32>
/// %dst0 = memref.reshape %src(%shape0)
///          : (memref<4x1xf32>, memref<2xi32>) -> memref<2x2xf32>
/// // Flatten unranked memref.
/// %dst = memref.reshape %src(%shape)
///          : (memref<*xf32>, memref<1xi32>) -> memref<?xf32>
/// ```
///
/// b. Source type is ranked or unranked. Shape argument has dynamic size.
/// Result type is unranked.
///
/// ```mlir
/// // Reshape dynamically-shaped 1D memref.
/// %dst = memref.reshape %src(%shape)
///          : (memref<?xf32>, memref<?xi32>) -> memref<*xf32>
/// // Reshape unranked memref.
/// %dst = memref.reshape %src(%shape)
///          : (memref<*xf32>, memref<?xi32>) -> memref<*xf32>
/// ```
#[mlir::op("memref.reshape", asm_name = "reshape", format = "$source `(` $shape `)` attr-dict `:` functional-type($source $shape, $result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(read(operand = 1)), kinds(operands = [K::MemRef, K::MemRef], results = [K::MemRef]))]
pub struct ReshapeOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub source_ty: Type<'a>,
    pub shape_ty: Type<'a>,
    pub result: Type<'a>,
}
