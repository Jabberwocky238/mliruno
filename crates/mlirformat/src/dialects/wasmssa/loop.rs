#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.loop`: Create a nesting level that define its entry as jump target.
///
/// Represents a Wasm loop construct. This defines a nesting level with
/// a label at the entry of the region.
///
/// Example:
///
/// ```mlir
/// wasmssa.loop {
///
/// } > ^successor
/// ```
#[mlir::op("wasmssa.loop", format = "(`(`$inputs^`)` `:` type($inputs))? attr-dict `:` $body `>` $target", traits(IsTerminator))]
pub struct LoopOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub body: RegionId,
    #[successor]
    pub target: BlockId,
    pub inputs_ty: Vec<Type<'a>>,
}
