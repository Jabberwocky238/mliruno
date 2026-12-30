use super::*;

use mlircontext::Attr;

/// All-slice over a device grid.
#[mlir::op(
    "shard.all_slice",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `slice_axis` `=` $slice_axis attr-dict `:` type($input) `->` type($result)",
    traits(Pure, AnyTypeOf<AnyNon0RankedTensor>(input, result), SameOperandsAndResultElementType)
)]
pub struct AllSliceOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attr>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub slice_axis: Attr,
    pub result: Ty,
}

impl AllSliceOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `AllSliceOp::getAsmResultNames`
fn names(_: &AllSliceOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("all_slice"))]
}
