use super::*;

use mlircontext::Attr;

/// All-to-all over a device grid.
#[mlir::op(
    "shard.all_to_all",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `split_axis` `=` $split_axis `concat_axis` `=` $concat_axis attr-dict `:` type($input) `->` type($result)",
    traits(Pure, AnyTypeOf<AnyNon0RankedTensor>(input, result), SameOperandsAndResultElementType)
)]
pub struct AllToAllOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attr>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub split_axis: Attr,
    #[attr(int = "index")]
    pub concat_axis: Attr,
    pub result: Ty,
}

impl AllToAllOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `AllToAllOp::getAsmResultNames`
fn names(_: &AllToAllOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("all_to_all"))]
}
