#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.block_return`: Return from the current block
///
/// Escape from the current nesting level and return the control flow to its successor.
/// Optionally, mark the arguments that should be transfered to the successor block.
///
/// This shouldn't be confused with branch operations that targets the label defined
/// by the nesting level operation.
///
/// For instance, a `wasmssa.block_return` in a loop will give back control to the
/// successor of the loop, where a `branch` targeting the loop will flow back to the entry block of the loop.
///
/// Example:
///
/// ```mlir
/// wasmssa.block_return
/// ```
#[mlir::op("wasmssa.block_return", format = "($inputs^ `:` type($inputs))? attr-dict", traits(IsTerminator))]
pub struct BlockReturnOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
}
