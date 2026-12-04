#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.rank`: rank operation
///
/// The `memref.rank` operation takes a memref operand and returns its rank.
///
/// Example:
///
/// ```mlir
/// %0 = memref.rank %arg0 : memref<*xf32>
/// %1 = memref.rank %arg1 : memref<?x?xf32>
/// ```
#[mlir::op("memref.rank", format = "$memref attr-dict `:` type($memref)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::MemRef], results = [K::Index]))]
pub struct RankOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
