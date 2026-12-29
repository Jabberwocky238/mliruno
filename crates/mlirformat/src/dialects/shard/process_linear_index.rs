use super::*;

use mlircontext::Attr;

/// Get the linear index of the current device.
#[mlir::op(
    "shard.process_linear_index",
    asm_names = names,
    format = "`on` $grid attr-dict `:` type($result)",
    traits(Pure, FlatSymbolRefAttr(grid), Index(result))
)]
pub struct ProcessLinearIndexOp {
    pub grid: Attr,
    pub result: Ty,
}

/// MLIR 的 `ProcessLinearIndexOp::getAsmResultNames`
fn names(_: &ProcessLinearIndexOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("proc_linear_idx"))]
}
