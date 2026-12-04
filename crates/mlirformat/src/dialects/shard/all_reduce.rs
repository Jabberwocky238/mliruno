#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.all_reduce`: All-reduce over a device grid.
///
/// Reduces the input tensor across all devices within the groups defined by
/// `grid_axes`, using the specified reduction method. The operation performs an
/// element-wise reduction over the tensor slices from all devices in each group.
/// Each device in a group receives a replicated copy of the reduction result.
/// The accumulation element type is determined by the result type and does not
/// need to match the input element type. Before performing the reduction, each
/// input element is converted to the result element type.
///
/// Attributes:
/// `reduction`: Indicates the reduction method.
///
/// Example:
/// ```text
/// %1 = shard.all_reduce %0 on @grid0 grid_axes = [1, 0] reduction = <max>
///   : tensor<3x4xf32> -> tensor<3x4xf64>
/// ```
#[mlir::op("shard.all_reduce", asm_name = "all_reduce", format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`reduction` `=` $reduction^)? attr-dict `:` type($input) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape), effects(), ods("grid" = C::FlatSymbolRef, "grid_axes" = C::DenseArray { elem: Elem::Int(16), order: None, min: None }, "reduction" = C::DialectCases("shard.partial", Pick::OneOf(&["sum", "max", "min", "product", "average", "bitwise_and", "bitwise_or", "bitwise_xor", "generic"]))))]
pub struct AllReduceOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(dialect = "shard<partial", default = "sum")]
    pub reduction: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
