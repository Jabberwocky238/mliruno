#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.process_multi_index`: Get the multi index of current device along specified grid axes.
///
/// It is used in the SPMD format of IR.
/// The `axes` mush be non-negative and less than the total number of grid axes.
/// If the axes are empty then get the index along all axes.
#[mlir::op("shard.process_multi_index", asm_name = "proc_linear_idx", format = "`on` $grid (`axes` `=` $axes^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("grid" = C::FlatSymbolRef, "axes" = C::DenseArray { elem: Elem::Int(16), order: None, min: None }))]
pub struct ProcessMultiIndexOp<'a> {
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub axes: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Vec<Type<'a>>,
}
