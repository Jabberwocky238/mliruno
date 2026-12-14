use super::*;

/// Reduce over a device grid.
#[mlir::op(
    "shard.reduce",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`reduction` `=` $reduction^)? `root` `=` index_list($root_dynamic, $root) attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FlatSymbolRefAttr(grid), AnyRankedTensor(input, result), DenseI64ArrayAttr(root), Index(root_dynamic), AllShapesMatch(input, result))
)]
pub struct ReduceOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(dialect = "shard<partial", default = "sum")]
    pub reduction: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub root: Attribute<'static>,
    pub root_dynamic: Vec<ValueId>,
    pub result: Type<'static>,
}

/// MLIR 的 `ReduceOp::getAsmResultNames`
fn names(_: &ReduceOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("reduce"))]
}
