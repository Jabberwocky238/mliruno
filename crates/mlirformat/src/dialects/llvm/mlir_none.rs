#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.none`: Defines a value containing an empty token to LLVM type.
///
/// MLIR does not have a way to spell the LLVM IR `none` token literal. This
/// operation produces a builtin `!token` SSA value that lowers to
/// `llvm::ConstantTokenNone` in LLVM IR.
///
/// Examples:
///
/// ```mlir
/// %0 = llvm.mlir.none : !token
/// ```
#[mlir::op("llvm.mlir.none", format = "attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct NoneTokenOp<'a> {
    #[dtype(is = token)]
    pub res: Type<'a>,
}
