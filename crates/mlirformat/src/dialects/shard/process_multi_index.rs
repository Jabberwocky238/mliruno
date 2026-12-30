use super::*;

use mlircontext::Attr;

/// Get the multi index of current device along specified grid axes.
#[mlir::op(
    "shard.process_multi_index",
    format = "`on` $grid (`axes` `=` $axes^)? attr-dict `:` type($result)",
    traits(Pure, FlatSymbolRefAttr(grid), Index(result))
)]
pub struct ProcessMultiIndexOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub axes: Option<Attr>,
    pub result: Vec<Ty>,
}

impl ProcessMultiIndexOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `ProcessMultiIndexOp::getAsmResultNames`
fn names(_: &ProcessMultiIndexOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("proc_linear_idx"))]
}
