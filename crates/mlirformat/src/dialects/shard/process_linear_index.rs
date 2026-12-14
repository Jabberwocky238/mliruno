use super::*;

/// Get the linear index of the current device.
#[mlir::op(
    "shard.process_linear_index",
    asm_names = names,
    format = "`on` $grid attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FlatSymbolRefAttr(grid), Index(result))
)]
pub struct ProcessLinearIndexOp {
    pub grid: Attribute<'static>,
    pub result: Type<'static>,
}

/// MLIR 的 `ProcessLinearIndexOp::getAsmResultNames`
fn names(_: &ProcessLinearIndexOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("proc_linear_idx"))]
}
