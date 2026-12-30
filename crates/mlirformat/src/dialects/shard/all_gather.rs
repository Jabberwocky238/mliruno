use super::*;

use mlircontext::Attr;

/// All-gather over a device grid.
#[mlir::op(
    "shard.all_gather",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `gather_axis` `=` $gather_axis attr-dict `:` type($input) `->` type($result)",
    traits(Pure, AnyTypeOf<(AnyMemRef, AnyRankedTensor)>(input, result), SameOperandsAndResultElementType)
)]
pub struct AllGatherOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attr>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub gather_axis: Attr,
    pub result: Ty,
}

impl AllGatherOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `AllGatherOp::getAsmResultNames`
fn names(_: &AllGatherOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("all_gather"))]
}
