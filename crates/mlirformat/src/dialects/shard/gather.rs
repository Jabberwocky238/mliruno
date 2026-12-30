use super::*;

use mlircontext::Attr;

/// Gather over a device grid.
#[mlir::op(
    "shard.gather",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `gather_axis` `=` $gather_axis `root` `=` index_list($root_dynamic, $root) attr-dict `:` functional-type(operands, results)",
    traits(Pure, FlatSymbolRefAttr(grid), AnyTypeOf<AnyNon0RankedTensor>(input, result), IndexAttr(gather_axis), DenseI64ArrayAttr(root), Index(root_dynamic), AllRanksMatch(input, result), AllElementTypesMatch(input, result))
)]
pub struct GatherOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attr>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub gather_axis: Attr,
    #[attr(dense = "i64")]
    pub root: Attr,
    pub root_dynamic: Vec<ValueId>,
    pub result: Ty,
}

impl GatherOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `GatherOp::getAsmResultNames`
fn names(_: &GatherOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("gather"))]
}
