use mlircontext::{RegionId, Ty, ValueId};
use mlirformat::mlir;

/// 两个 region 的条件 op（行为"region 分支"由测试登记）
#[mlir::op(
    "test.if",
    format = "$condition $then_region `else` $else_region attr-dict `:` type($result)",
    traits(HasRecursiveMemoryEffects)
)]
pub struct If {
    pub condition: ValueId,
    pub then_region: RegionId,
    pub else_region: RegionId,
    pub result: Ty,
}
