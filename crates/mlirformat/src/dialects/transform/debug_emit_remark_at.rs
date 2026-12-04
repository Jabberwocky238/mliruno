#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.debug.emit_remark_at`: Print a message as diagnostic remark attached to payload
///
/// This operation emits a diagnostic remark with the given message at the
/// location of each payload object associated with the argument. The argument
/// may be an operation or a value handle.
///
/// This operation always succeeds.
#[mlir::op("transform.debug.emit_remark_at", format = "$at `,` $message attr-dict `:` type($at)")]
pub struct EmitRemarkAtOp<'a> {
    #[slot(at_ty)]
    pub at: ValueId,
    pub message: Attribute<'a>,
    pub at_ty: Type<'a>,
}
