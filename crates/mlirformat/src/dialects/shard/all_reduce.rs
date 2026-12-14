use super::*;

/// All-reduce over a device grid.
#[mlir::op(
    "shard.all_reduce",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`reduction` `=` $reduction^)? attr-dict `:` type($input) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<(AnyMemRef, AnyRankedTensor)>(input, result), SameOperandsAndResultShape)
)]
pub struct AllReduceOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(dialect = "shard<partial", default = "sum")]
    pub reduction: Option<Attribute<'static>>,
    pub result: Type<'static>,
}

/// MLIR 的 `AllReduceOp::getAsmResultNames`
fn names(_: &AllReduceOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("all_reduce"))]
}
