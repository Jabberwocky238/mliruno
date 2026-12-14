use super::*;

/// All-slice over a device grid.
#[mlir::op(
    "shard.all_slice",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `slice_axis` `=` $slice_axis attr-dict `:` type($input) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<AnyNon0RankedTensor>(input, result), SameOperandsAndResultElementType, SameOperandsAndResultRank)
)]
pub struct AllSliceOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub slice_axis: Attribute<'static>,
    pub result: Type<'static>,
}

/// MLIR 的 `AllSliceOp::getAsmResultNames`
fn names(_: &AllSliceOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("all_slice"))]
}
