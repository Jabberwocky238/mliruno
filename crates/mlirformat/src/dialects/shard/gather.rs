use super::*;

/// Gather over a device grid.
#[mlir::op(
    "shard.gather",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `gather_axis` `=` $gather_axis `root` `=` index_list($root_dynamic, $root) attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FlatSymbolRefAttr(grid), AnyTypeOf<AnyNon0RankedTensor>(input, result), IndexAttr(gather_axis), DenseI64ArrayAttr(root), Index(root_dynamic), AllRanksMatch(input, result), AllElementTypesMatch(input, result))
)]
pub struct GatherOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub gather_axis: Attribute<'static>,
    #[attr(dense = "i64")]
    pub root: Attribute<'static>,
    pub root_dynamic: Vec<ValueId>,
    pub result: Type<'static>,
}

/// MLIR 的 `GatherOp::getAsmResultNames`
fn names(_: &GatherOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("gather"))]
}
