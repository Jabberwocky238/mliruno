use super::*;

/// Switch operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "emitc.switch",
    generic_only,
    traits(HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct SwitchOp {
    pub arg: ValueId,
    #[attr(dense = "i64")]
    pub cases: Attribute<'static>,
    #[name = "defaultRegion"]
    pub default_region: RegionId,
    #[name = "caseRegions"]
    pub case_regions: Vec<RegionId>,
}
