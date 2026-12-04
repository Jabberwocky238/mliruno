#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.await`: blocks the caller thread until the operand becomes available
///
/// The `async.runtime.await` operation blocks the caller thread until the
/// operand becomes available or error.
#[mlir::op("async.runtime.await", format = "$operand attr-dict `:` type($operand)")]
pub struct RuntimeAwaitOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
}
