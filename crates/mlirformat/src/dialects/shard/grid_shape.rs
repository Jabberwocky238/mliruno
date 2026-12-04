#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.grid_shape`: Get the shape of the grid.
#[mlir::op("shard.grid_shape", asm_name = "grid_shape", format = "$grid (`axes` `=` $axes^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("grid" = C::FlatSymbolRef, "axes" = C::DenseArray { elem: Elem::Int(16), order: None, min: None }))]
pub struct GridShapeOp<'a> {
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub axes: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Vec<Type<'a>>,
}
