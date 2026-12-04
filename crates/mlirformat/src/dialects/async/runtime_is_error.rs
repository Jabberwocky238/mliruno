#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.is_error`: returns true if token, value or group is in error state
///
/// The `async.runtime.is_error` operation returns true if the token, value or
/// group (any of the async runtime values) is in the error state. It is the
/// caller responsibility to check error state after the call to `await` or
/// resuming after `await_and_resume`.
#[mlir::op("async.runtime.is_error", format = "$operand attr-dict `:` type($operand)", results(is_error), kinds(results = [K::Integer]))]
pub struct RuntimeIsErrorOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(is = i1)]
    pub is_error: Type<'a>,
}
