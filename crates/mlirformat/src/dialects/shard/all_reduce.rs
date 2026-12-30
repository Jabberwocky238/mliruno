use super::*;

use mlircontext::Attr;

/// All-reduce over a device grid.
#[mlir::op(
    "shard.all_reduce",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`reduction` `=` $reduction^)? attr-dict `:` type($input) `->` type($result)",
    traits(Pure, AnyTypeOf<(AnyMemRef, AnyRankedTensor)>(input, result), SameOperandsAndResultShape)
)]
pub struct AllReduceOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attr>,
    pub input: ValueId,
    #[attr(default = "sum")]
    pub reduction: Option<ReductionKind>,
    pub result: Ty,
}

impl AllReduceOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `AllReduceOp::getAsmResultNames`
fn names(_: &AllReduceOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("all_reduce"))]
}
