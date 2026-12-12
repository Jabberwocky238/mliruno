use super::*;

/// For operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "emitc.for",
    generic_only,
    traits(HasRecursiveMemoryEffects, SingleBlock, AllTypesMatch(lower_bound, upper_bound, step))
)]
pub struct ForOp {
    #[name = "lowerBound"]
    pub lower_bound: ValueId,
    #[name = "upperBound"]
    pub upper_bound: ValueId,
    pub step: ValueId,
    pub region: RegionId,
}
