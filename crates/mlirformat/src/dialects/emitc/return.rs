#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.return`: Function return operation
///
/// The `emitc.return` operation represents a return operation within a function.
/// The operation takes zero or exactly one operand and produces no results.
/// The operand number and type must match the signature of the function
/// that contains the operation.
///
/// Example:
///
/// ```mlir
/// emitc.func @foo() -> (i32) {
///   ...
///   emitc.return %0 : i32
/// }
/// ```
#[mlir::op("emitc.return", format = "attr-dict ($operand^ `:` type($operand))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [FuncOp], IsTerminator, ReturnLike), effects())]
pub struct ReturnOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
}
