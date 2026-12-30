use mlircontext::{RegionId, ValueId};
use mlirformat::mlir;

/// trait 位 `LinalgOp`（结构化 op 一族）：纯张量语义时按 region 递归可推测
#[mlir::op(
    "test.structured",
    format = "$input $region attr-dict `:` type($input)",
    traits(HasRecursiveMemoryEffects, LinalgOp, NoTerminator, SingleBlock)
)]
pub struct Structured {
    pub input: ValueId,
    pub region: RegionId,
}
