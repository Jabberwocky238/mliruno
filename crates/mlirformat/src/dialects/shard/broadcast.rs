use super::*;

/// Broadcast over a device grid.
#[mlir::op(
    "shard.broadcast",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `root` `=` index_list($root_dynamic, $root) attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FlatSymbolRefAttr(grid), AnyRankedTensor(input, result), DenseI64ArrayAttr(root), Index(root_dynamic), AllShapesMatch(input, result), AllElementTypesMatch(input, result))
)]
pub struct BroadcastOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(dense = "i64")]
    pub root: Attribute<'static>,
    pub root_dynamic: Vec<ValueId>,
    pub result: Type<'static>,
}

/// MLIR 的 `BroadcastOp::getAsmResultNames`
fn names(_: &BroadcastOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("broadcast"))]
}
