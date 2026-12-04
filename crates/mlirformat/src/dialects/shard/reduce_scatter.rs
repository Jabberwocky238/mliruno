#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.reduce_scatter`: Reduce-scatter over a device grid.
///
/// Reduces the input tensor across all devices within the groups defined by
/// `grid_axes` using the specified reduction method. The reduction is performed
/// element-wise across the tensor pieces from all devices in the group.
/// After reduction, the reduction result is scattered (split and distributed)
/// across the device group along `scatter_dim`.
/// Example:
/// ```text
/// shard.grid @grid0(shape = 2x2)
/// ...
/// %1 = shard.reduce_scatter %0 on @grid0 grid_axes = [1]
///   reduction = <max> scatter_dim = 0
///   : tensor<2x2xf32> -> tensor<1x2xf64>
/// ```
/// Input:
/// ```text
///                           device
///                           (0, 1)
///                              ↓
///                  +-------+-------+  | scatter tensor
/// device (0, 0) -> |  1  2 |  5  6 |  | axis 0
///                  |  3  4 |  7  8 |  ↓
///                  +-------+-------+
/// device (1, 0) -> |  9 10 | 13 14 |
///                  | 11 12 | 15 16 |
///                  +-------+-------+
///                             ↑
///                           device
///                           (1, 1)
/// ```
/// Result:
/// ```text
/// +-------+
/// |  5  6 | <- devices (0, 0)
/// +-------+
/// |  7  8 | <- devices (0, 1)
/// +-------+
/// | 13 14 | <- devices (1, 0)
/// +-------+
/// | 15 16 | <- devices (1, 1)
/// +-------+
/// ```
#[mlir::op("shard.reduce_scatter", asm_name = "reduce_scatter", format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`reduction` `=` $reduction^)? `scatter_dim` `=` $scatter_dim attr-dict `:` type($input) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultRank), effects(), ods("grid" = C::FlatSymbolRef, "grid_axes" = C::DenseArray { elem: Elem::Int(16), order: None, min: None }, "reduction" = C::DialectCases("shard.partial", Pick::OneOf(&["sum", "max", "min", "product", "average", "bitwise_and", "bitwise_or", "bitwise_xor", "generic"])), "scatter_dim" = C::Index))]
pub struct ReduceScatterOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(dialect = "shard<partial", default = "sum")]
    pub reduction: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub scatter_dim: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
