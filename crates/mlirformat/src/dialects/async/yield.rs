#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.yield`: terminator for Async execute operation
///
/// The `async.yield` is a special terminator operation for the block inside
/// `async.execute` operation.
#[mlir::op("async.yield", format = "($operands^ `:` type($operands))? attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [crate::dialects::r#async::ExecuteOp], IsTerminator, ReturnLike), effects())]
pub struct YieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}
