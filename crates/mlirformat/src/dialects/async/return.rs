#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.return`: Async function return operation
///
/// The `async.return` is a special terminator operation for Async function.
///
/// Example:
///
/// ```mlir
/// async.func @foo() : !async.token {
///   return
/// }
/// ```
#[mlir::op("async.return", format = "attr-dict ($operands^ `:` type($operands))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [FuncOp], IsTerminator, ReturnLike), effects())]
pub struct ReturnOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}
