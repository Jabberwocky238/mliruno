use super::*;

/// If-then-else operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "emitc.if",
    generic_only,
    traits(HasRecursiveMemoryEffects, NoRegionArguments, SingleBlock)
)]
pub struct IfOp {
    #[dtype(is = i1)]
    pub condition: ValueId,
    #[name = "thenRegion"]
    pub then_region: RegionId,
    #[name = "elseRegion"]
    pub else_region: RegionId,
}
