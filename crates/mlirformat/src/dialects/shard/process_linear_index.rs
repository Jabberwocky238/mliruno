use super::*;

use mlircontext::Attr;

/// Get the linear index of the current device.
#[mlir::op(
    "shard.process_linear_index",
    format = "`on` $grid attr-dict `:` type($result)",
    traits(Pure, FlatSymbolRefAttr(grid), Index(result))
)]
pub struct ProcessLinearIndexOp {
    pub grid: Attr,
    pub result: Ty,
}

impl ProcessLinearIndexOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `ProcessLinearIndexOp::getAsmResultNames`
fn names(_: &ProcessLinearIndexOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("proc_linear_idx"))]
}
