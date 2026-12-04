#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.zero`: Creates a zero-initialized value of LLVM dialect type.
///
/// Unlike LLVM IR, MLIR does not have first-class zero-initialized values.
/// Such values must be created as SSA values using `llvm.mlir.zero`. This
/// operation has no operands or attributes. It creates a zero-initialized
/// value of the specified LLVM IR dialect type.
///
/// Example:
///
/// ```mlir
/// // Create a zero-initialized value for a structure with a 32-bit integer
/// // followed by a float.
/// %0 = llvm.mlir.zero : !llvm.struct<(i32, f32)>
/// ```
#[mlir::op("llvm.mlir.zero", format = "attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct ZeroOp<'a> {
    pub res: Type<'a>,
}
