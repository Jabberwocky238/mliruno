use super::*;

/// Scatter over a device grid.
#[mlir::op(
    "shard.scatter",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `scatter_dim` `=` $scatter_dim `root` `=` index_list($root_dynamic, $root) attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FlatSymbolRefAttr(grid), AnyTypeOf<AnyNon0RankedTensor>(input), AnyRankedTensor(result), IndexAttr(scatter_dim), DenseI64ArrayAttr(root), Index(root_dynamic), AllRanksMatch(input, result), AllElementTypesMatch(input, result))
)]
pub struct ScatterOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub scatter_dim: Attribute<'static>,
    #[attr(dense = "i64")]
    pub root: Attribute<'static>,
    pub root_dynamic: Vec<ValueId>,
    pub result: Type<'static>,
}

/// MLIR 的 `ScatterOp::getAsmResultNames`
fn names(_: &ScatterOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("scatter"))]
}
