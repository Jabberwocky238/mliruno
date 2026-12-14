use super::*;

/// For given grid index get the linear indices of the direct neighbor processes along the given split.
#[mlir::op(
    "shard.neighbors_linear_indices",
    asm_names = names,
    format = "`on` $grid `[` $device `]` `split_axes` `=` $split_axes attr-dict `:` type(results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FlatSymbolRefAttr(grid), Index(device, neighbor_down, neighbor_up))
)]
pub struct NeighborsLinearIndicesOp {
    pub grid: Attribute<'static>,
    pub device: Vec<ValueId>,
    #[attr(dense = "i16")]
    pub split_axes: Attribute<'static>,
    pub neighbor_down: Type<'static>,
    pub neighbor_up: Type<'static>,
}

/// MLIR 的 `NeighborsLinearIndicesOp::getAsmResultNames`
fn names(_: &NeighborsLinearIndicesOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("down_linear_idx")), Some(String::from("up_linear_idx"))]
}
