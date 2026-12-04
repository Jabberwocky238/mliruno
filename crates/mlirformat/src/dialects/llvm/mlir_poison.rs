#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.poison`: Creates a poison value of LLVM dialect type.
///
/// Unlike LLVM IR, MLIR does not have first-class poison values. Such values
/// must be created as SSA values using `llvm.mlir.poison`. This operation has
/// no operands or attributes. It creates a poison value of the specified LLVM
/// IR dialect type.
///
/// Example:
///
/// ```mlir
/// // Create a poison value for a structure with a 32-bit integer followed
/// // by a float.
/// %0 = llvm.mlir.poison : !llvm.struct<(i32, f32)>
/// ```
#[mlir::op("llvm.mlir.poison", format = "attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct PoisonOp<'a> {
    pub res: Type<'a>,
}
