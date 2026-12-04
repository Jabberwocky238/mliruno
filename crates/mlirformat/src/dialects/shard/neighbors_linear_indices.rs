#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.neighbors_linear_indices`: For given grid index get the linear indices of the direct neighbor processes along the given split.
///
/// Example:
/// ```text
/// shard.grid @grid0(shape = 10x20x30)
/// %c1 = arith.constant 1 : index
/// %c2 = arith.constant 2 : index
/// %c3 = arith.constant 3 : index
/// %idx = shard.neighbors_linear_indices on @grid[%c1, %c2, %c3] split_axes = [1] : index
/// ```
/// The above returns two indices, `633` and `693`, which correspond to the
/// index of the previous process `(1, 1, 3)`, and the next process
/// `(1, 3, 3)` along the split axis `1`.
///
/// A negative value is returned if there is no neighbor in the respective
/// direction along the given `split_axes`.
#[mlir::op("shard.neighbors_linear_indices", format = "`on` $grid `[` $device `]` `split_axes` `=` $split_axes attr-dict `:` qualified(type($neighbor_down)) `,` qualified(type($neighbor_up))", results(neighbor_down, neighbor_up), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("grid" = C::FlatSymbolRef, "split_axes" = C::DenseArray { elem: Elem::Int(16), order: None, min: None }), kinds(results = [K::Index, K::Index]))]
pub struct NeighborsLinearIndicesOp<'a> {
    #[slot(device_ty)]
    pub device: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16")]
    pub split_axes: Attribute<'a>,
    #[dtype(is = index)]
    pub device_ty: Type<'a>,
    #[dtype(is = index)]
    pub neighbor_down: Type<'a>,
    #[dtype(is = index)]
    pub neighbor_up: Type<'a>,
}
