#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from shard.gen.rs ----

/// `shard.all_gather`: All-gather over a device grid.
///
/// Concatenates all tensor slices from a device group defined by `grid_axes` along
/// the tensor dimension `gather_axis` and replicates the result across all devices
/// in the group.
///
/// Example:
/// ```mlir
/// shard.grid @grid0(shape = 2x2)
/// ...
/// %1 = shard.all_gather %0 on @grid0 grid_axes = [1] gather_axis = 1
///   : tensor<2x2xi8> -> tensor<2x4xi8>
/// ```
/// Input:
/// ```text
///                  +-------+-------+
/// device (0, 0) -> |  1  2 |  5  6 | <- device (0, 1)
///                  |  3  4 |  7  8 |
///                  +-------+-------+
/// device (1, 0) -> |  9 10 | 13 14 | <- device (1, 1)
///                  | 11 12 | 15 16 |
///                  +-------+-------+
/// ```
/// Result:
/// ```text
/// gather tensor
/// axis 1
/// ------------>
/// +-------------+
/// |  1  2  5  6 | <- devices (0, 0) and (0, 1)
/// |  3  4  7  8 |
/// +-------------+
/// |  9 10 13 14 | <- devices (1, 0) and (1, 1)
/// | 11 12 15 16 |
/// +-------------+
/// ```
#[mlir::op("shard.all_gather", asm_name = "all_gather", format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `gather_axis` `=` $gather_axis attr-dict `:` type($input) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType, SameOperandsAndResultRank), effects(), ods("grid" = C::FlatSymbolRef, "grid_axes" = C::DenseArray { elem: Elem::Int(16), order: None, min: None }, "gather_axis" = C::Index))]
pub struct AllGatherOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub gather_axis: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
