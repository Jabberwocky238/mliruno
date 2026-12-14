use super::*;

/// Get the multi index of current device along specified grid axes.
#[mlir::op(
    "shard.process_multi_index",
    asm_names = names,
    format = "`on` $grid (`axes` `=` $axes^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FlatSymbolRefAttr(grid), Index(result))
)]
pub struct ProcessMultiIndexOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub axes: Option<Attribute<'static>>,
    pub result: Vec<Type<'static>>,
}

/// MLIR 的 `ProcessMultiIndexOp::getAsmResultNames`
fn names(_: &ProcessMultiIndexOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("proc_linear_idx"))]
}
