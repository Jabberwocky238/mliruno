use super::*;

/// Shift over a device grid.
#[mlir::op(
    "shard.shift",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `shift_axis` `=` $shift_axis `offset` `=` $offset (`rotate` $rotate^)? attr-dict `:` type($input) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<AnyNon0RankedTensor>(input), AnyRankedTensor(result), SameOperandsAndResultElementType, SameOperandsAndResultShape)
)]
pub struct ShiftOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub shift_axis: Attribute<'static>,
    #[attr(int = "i64")]
    pub offset: Attribute<'static>,
    pub rotate: bool,
    pub result: Type<'static>,
}

/// MLIR 的 `ShiftOp::getAsmResultNames`
fn names(_: &ShiftOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("shift"))]
}
