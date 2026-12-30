use super::*;

use mlircontext::Attr;

/// For given grid index get the linear indices of the direct neighbor processes along the given split.
#[mlir::op(
    "shard.neighbors_linear_indices",
    format = "`on` $grid `[` $device `]` `split_axes` `=` $split_axes attr-dict `:` type(results)",
    traits(Pure, FlatSymbolRefAttr(grid), Index(device, neighbor_down, neighbor_up))
)]
pub struct NeighborsLinearIndicesOp {
    pub grid: Attr,
    pub device: Vec<ValueId>,
    #[attr(dense = "i16")]
    pub split_axes: Attr,
    pub neighbor_down: Ty,
    pub neighbor_up: Ty,
}

impl NeighborsLinearIndicesOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `NeighborsLinearIndicesOp::getAsmResultNames`
fn names(_: &NeighborsLinearIndicesOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("down_linear_idx")), Some(String::from("up_linear_idx"))]
}
