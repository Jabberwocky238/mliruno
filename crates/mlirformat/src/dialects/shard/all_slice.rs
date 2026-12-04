#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.all_slice`: All-slice over a device grid.
///
/// Within each device group defined by `grid_axes`, slices the input tensor along
/// the `slice_axis` dimension. It can be viewed as the inverse of an all-gather if
/// the input data is replicated along the `slice_axis`.
/// Each process simply crops its local data to the slice corresponding to its
/// in-group device index.
/// Notice: `AllSliceOp` does not involve any communication between devices and
///         devices within a group may not have replicated input data.
///
/// Example:
/// ```mlir
/// shard.grid @grid0(shape = 2x2)
/// ...
/// %1 = shard.all_slice %0 on @grid0 grid_axes = [1] slice_axis = 1
///   : tensor<2x4xi8> -> tensor<2x2xi8>
/// ```
/// Input:
/// ```text
/// +-------------+
/// |  1  2  5  6 | <- devices (0, 0) and (0, 1)
/// |  3  4  7  8 |
/// +-------------+
/// |  9 10 13 14 | <- devices (1, 0) and (1, 1)
/// | 11 12 15 16 |
/// +-------------+
/// ```
/// Result:
/// ```text
/// slice tensor
/// axis 1
/// ------------>
///                  +-------+-------+
/// device (0, 0) -> |  1  2 |  5  6 | <- device (0, 1)
///                  |  3  4 |  7  8 |
///                  +-------+-------+
/// device (1, 0) -> |  9 10 | 13 14 | <- device (1, 1)
///                  | 11 12 | 15 16 |
///                  +-------+-------+
/// ```
#[mlir::op("shard.all_slice", asm_name = "all_slice", format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `slice_axis` `=` $slice_axis attr-dict `:` type($input) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType, SameOperandsAndResultRank), effects(), ods("grid" = C::FlatSymbolRef, "grid_axes" = C::DenseArray { elem: Elem::Int(16), order: None, min: None }, "slice_axis" = C::Index), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct AllSliceOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub slice_axis: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
