#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.outline`: Outlines a loop into a named function
///
/// Moves the loop into a separate function with the specified name and replaces
/// the loop in the Payload IR with a call to that function. Takes care of
/// forwarding values that are used in the loop as function arguments. If the
/// operand is associated with more than one loop, each loop will be outlined
/// into a separate function. The provided name is used as a _base_ for forming
/// actual function names following `SymbolTable` auto-renaming scheme to avoid
/// duplicate symbols. Expects that all ops in the Payload IR have a
/// `SymbolTable` ancestor (typically true because of the top-level module).
///
/// #### Return Modes
///
/// Returns a handle to the list of outlined functions and a handle to the
/// corresponding function call operations in the same order as the operand
/// handle.
///
/// Produces a definite failure if outlining failed for any of the targets.
#[mlir::op("transform.loop.outline", format = "$target attr-dict `:` functional-type($target, $function $call)", results(function, call))]
pub struct LoopOutlineOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub func_name: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub function: Type<'a>,
    pub call: Type<'a>,
}
