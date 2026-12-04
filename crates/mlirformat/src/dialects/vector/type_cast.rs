#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.type_cast`: type_cast op converts a scalar memref to a vector memref
///
/// Performs a conversion from a memref with scalar element to a memref with a
/// *single* vector element, copying the shape of the memref to the vector. This
/// is the minimal viable operation that is required to makeke
/// super-vectorization operational. It can be seen as a special case of the
/// `view` operation but scoped in the super-vectorization context.
///
/// Example:
///
/// ```mlir
/// %A  = memref.alloc() : memref<5x4x3xf32>
/// %VA = vector.type_cast %A : memref<5x4x3xf32> to memref<vector<5x4x3xf32>>
/// ```
#[mlir::op("vector.type_cast", format = "$memref attr-dict `:` type($memref) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::MemRef], results = [K::MemRef]))]
pub struct TypeCastOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    pub memref_ty: Type<'a>,
    pub result: Type<'a>,
}
