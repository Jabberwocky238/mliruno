use super::*;

/// All-to-all over a device grid.
#[mlir::op(
    "shard.all_to_all",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `split_axis` `=` $split_axis `concat_axis` `=` $concat_axis attr-dict `:` type($input) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<AnyNon0RankedTensor>(input, result), SameOperandsAndResultElementType, SameOperandsAndResultRank)
)]
pub struct AllToAllOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(int = "index")]
    pub split_axis: Attribute<'static>,
    #[attr(int = "index")]
    pub concat_axis: Attribute<'static>,
    pub result: Type<'static>,
}

/// MLIR 的 `AllToAllOp::getAsmResultNames`
fn names(_: &AllToAllOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("all_to_all"))]
}
