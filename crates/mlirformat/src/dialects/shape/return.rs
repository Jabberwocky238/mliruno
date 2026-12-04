#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.return`: Shape function return operation
///
/// The `shape.return` operation represents a return operation within a
/// function.  The operation takes variable number of operands and produces no
/// results.
#[mlir::op("shape.return", format = "attr-dict ($operands^ `:` type($operands))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [FuncOp], IsTerminator, ReturnLike), effects())]
pub struct ReturnOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}
