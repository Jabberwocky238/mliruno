use super::*;

/// Do-while operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "emitc.do",
    generic_only,
    traits(HasRecursiveMemoryEffects, NoTerminator)
)]
pub struct DoOp {
    #[name = "bodyRegion"]
    pub body_region: RegionId,
    #[name = "conditionRegion"]
    pub condition_region: RegionId,
}
