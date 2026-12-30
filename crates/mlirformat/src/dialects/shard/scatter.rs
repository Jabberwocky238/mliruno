use super::*;

use mlircontext::Attr;

/// Scatter over a device grid.
#[mlir::op(
    "shard.scatter",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `scatter_dim` `=` $scatter_dim `root` `=` index_list($root_dynamic, $root) attr-dict `:` functional-type(operands, results)",
    traits(Pure, FlatSymbolRefAttr(grid), AnyTypeOf<AnyNon0RankedTensor>(input), AnyRankedTensor(result), IndexAttr(scatter_dim), DenseI64ArrayAttr(root), Index(root_dynamic), AllRanksMatch(input, result), AllElementTypesMatch(input, result))
)]
pub struct ScatterOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attr>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub scatter_dim: Attr,
    #[attr(dense = "i64")]
    pub root: Attr,
    pub root_dynamic: Vec<ValueId>,
    pub result: Ty,
}

impl ScatterOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `ScatterOp::getAsmResultNames`
fn names(_: &ScatterOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("scatter"))]
}
