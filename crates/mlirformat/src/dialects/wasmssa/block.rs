#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.block`: Create a nesting level with a label at its exit.
///
/// Defines a Wasm block, creating a new nested scope.
/// A block contains a body region and an optional list of input values.
/// Control can enter the block and later branch out to the block target.
/// Example:
///
/// ```mlir
/// wasmssa.block {
///
///   // instructions
///
/// } > ^successor
/// ```
#[mlir::op("wasmssa.block", format = "(`(`$inputs^`)` `:` type($inputs))? attr-dict `:` $body `>` $target", traits(IsTerminator))]
pub struct BlockOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub body: RegionId,
    #[successor]
    pub target: BlockId,
    pub inputs_ty: Vec<Type<'a>>,
}
