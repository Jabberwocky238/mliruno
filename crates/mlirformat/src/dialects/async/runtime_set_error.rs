#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.set_error`: switches token or value to error state
///
/// The `async.runtime.set_error` operation switches async token or value
/// state to error.
#[mlir::op("async.runtime.set_error", format = "$operand attr-dict `:` type($operand)")]
pub struct RuntimeSetErrorOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
}
