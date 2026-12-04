#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.process_linear_index`: Get the linear index of the current device.
///
/// Example:
/// ```text
/// %idx = shard.process_linear_index on @grid : index
/// ```
/// if `@grid` has shape `(10, 20, 30)`, a device with multi
/// index `(1, 2, 3)` will have linear index `3 + 30*2 + 20*30*1`.
#[mlir::op("shard.process_linear_index", asm_name = "proc_linear_idx", format = "`on` $grid attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("grid" = C::FlatSymbolRef), kinds(results = [K::Index]))]
pub struct ProcessLinearIndexOp<'a> {
    pub grid: Attribute<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
