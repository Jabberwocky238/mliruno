#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.undef`: Creates an undefined value of LLVM dialect type.
///
/// Unlike LLVM IR, MLIR does not have first-class undefined values. Such values
/// must be created as SSA values using `llvm.mlir.undef`. This operation has no
/// operands or attributes. It creates an undefined value of the specified LLVM
/// IR dialect type.
///
/// Example:
///
/// ```mlir
/// // Create a structure with a 32-bit integer followed by a float.
/// %0 = llvm.mlir.undef : !llvm.struct<(i32, f32)>
/// ```
#[mlir::op("llvm.mlir.undef", format = "attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct UndefOp<'a> {
    pub res: Type<'a>,
}
