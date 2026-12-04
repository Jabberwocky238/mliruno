#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.debug_print`: Prints the input shape or size
///
/// Prints the input dim or shape and passes through input.
///
/// Note: This is intended for testing and debugging only.
///
/// Generic form only (no assembly format).
#[mlir::op("shape.debug_print", results(output))]
pub struct DebugPrintOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
