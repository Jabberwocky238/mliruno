use super::*;

/// Reduce-scatter over a device grid.
#[mlir::op(
    "shard.reduce_scatter",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`reduction` `=` $reduction^)? `scatter_dim` `=` $scatter_dim attr-dict `:` type($input) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<(AnyMemRef, AnyRankedTensor)>(input, result), SameOperandsAndResultRank, FlatSymbolRefAttr(grid), IndexAttr(scatter_dim))
)]
pub struct ReduceScatterOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(dialect = "shard<partial", default = "sum")]
    pub reduction: Option<Attribute<'static>>,
    #[attr(int = "index")]
    pub scatter_dim: Attribute<'static>,
    pub result: Type<'static>,
}

/// MLIR 的 `ReduceScatterOp::getAsmResultNames`
fn names(_: &ReduceScatterOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("reduce_scatter"))]
}
