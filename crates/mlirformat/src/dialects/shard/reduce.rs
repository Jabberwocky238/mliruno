use super::*;

use mlircontext::Attr;

/// Reduce over a device grid.
#[mlir::op(
    "shard.reduce",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`reduction` `=` $reduction^)? `root` `=` index_list($root_dynamic, $root) attr-dict `:` functional-type(operands, results)",
    traits(Pure, FlatSymbolRefAttr(grid), AnyRankedTensor(input, result), DenseI64ArrayAttr(root), Index(root_dynamic), AllShapesMatch(input, result))
)]
pub struct ReduceOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attr>,
    pub input: ValueId,
    #[attr(default = "sum")]
    pub reduction: Option<ReductionKind>,
    #[attr(dense = "i64")]
    pub root: Attr,
    pub root_dynamic: Vec<ValueId>,
    pub result: Ty,
}

impl ReduceOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `ReduceOp::getAsmResultNames`
fn names(_: &ReduceOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("reduce"))]
}
