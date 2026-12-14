use super::*;

/// All-gather over a device grid.
#[mlir::op(
    "shard.all_gather",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `gather_axis` `=` $gather_axis attr-dict `:` type($input) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<(AnyMemRef, AnyRankedTensor)>(input, result), SameOperandsAndResultElementType, SameOperandsAndResultRank)
)]
pub struct AllGatherOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub gather_axis: Attribute<'static>,
    pub result: Type<'static>,
}

/// MLIR 的 `AllGatherOp::getAsmResultNames`
fn names(_: &AllGatherOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("all_gather"))]
}
