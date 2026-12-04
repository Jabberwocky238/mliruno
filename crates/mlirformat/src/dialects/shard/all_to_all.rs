#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.all_to_all`: All-to-all over a device grid.
///
/// Each participant logically splits its input along split_axis,
/// then scatters the resulting pieces across the group defined by `grid_axes`.
/// After receiving data pieces from other participants' scatters,
/// it concatenates them along concat_axis to produce the final result.
///
/// Example:
/// ```text
/// shard.grid @grid0(shape = 3)
/// ...
/// %1 = shard.all_to_all %0 on @grid0 grid_axes = [0]
///   split_axis = 0 concat_axis = 0
///   : tensor<3x2xi8> -> tensor<3x2xi8>
/// ```
/// Input:
/// ```text
///  device  device  device
///  (0)     (1)     (2)
/// +-------+-------+-------+  | split and concat along
/// | 11 12 | 21 22 | 31 32 |  | tensor axis 0
/// | 13 14 | 23 24 | 33 34 |  ↓
/// | 15 16 | 25 26 | 35 36 |
/// +-------+-------+-------+
/// ```
/// Result:
/// ```text
///  device  device  device
///  (0)     (1)     (2)
/// +-------+-------+-------+
/// | 11 12 | 13 14 | 15 16 |
/// | 21 22 | 23 24 | 25 26 |
/// | 31 32 | 33 34 | 35 36 |
/// +-------+-------+-------+
/// ```
#[mlir::op("shard.all_to_all", asm_name = "all_to_all", format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `split_axis` `=` $split_axis `concat_axis` `=` $concat_axis attr-dict `:` type($input) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType, SameOperandsAndResultRank), effects(), ods("grid" = C::FlatSymbolRef, "grid_axes" = C::DenseArray { elem: Elem::Int(16), order: None, min: None }, "split_axis" = C::Index, "concat_axis" = C::Index), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct AllToAllOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub split_axis: Attribute<'a>,
    #[attr(int = "index")]
    pub concat_axis: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
