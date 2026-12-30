use super::*;

use mlircontext::Attr;

/// Shift over a device grid.
#[mlir::op(
    "shard.shift",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `shift_axis` `=` $shift_axis `offset` `=` $offset (`rotate` $rotate^)? attr-dict `:` type($input) `->` type($result)",
    traits(Pure, AnyTypeOf<AnyNon0RankedTensor>(input), AnyRankedTensor(result), SameOperandsAndResultElementType, SameOperandsAndResultShape)
)]
pub struct ShiftOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attr>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub shift_axis: Attr,
    #[attr(int = "i64")]
    pub offset: Attr,
    pub rotate: bool,
    pub result: Ty,
}

impl ShiftOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `ShiftOp::getAsmResultNames`
fn names(_: &ShiftOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("shift"))]
}
