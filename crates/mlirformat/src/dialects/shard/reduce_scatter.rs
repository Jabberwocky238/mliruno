use super::*;

use mlircontext::Attr;

/// Reduce-scatter over a device grid.
#[mlir::op(
    "shard.reduce_scatter",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`reduction` `=` $reduction^)? `scatter_dim` `=` $scatter_dim attr-dict `:` type($input) `->` type($result)",
    traits(Pure, AnyTypeOf<(AnyMemRef, AnyRankedTensor)>(input, result), FlatSymbolRefAttr(grid), IndexAttr(scatter_dim))
)]
pub struct ReduceScatterOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attr>,
    pub input: ValueId,
    #[attr(default = "sum")]
    pub reduction: Option<ReductionKind>,
    #[attr(int = "index")]
    pub scatter_dim: Attr,
    pub result: Ty,
}

impl ReduceScatterOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `ReduceScatterOp::getAsmResultNames`
fn names(_: &ReduceScatterOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("reduce_scatter"))]
}
