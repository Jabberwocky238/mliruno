use super::*;

use mlircontext::Attr;

/// Switch operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "emitc.switch",
    traits(HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct SwitchOp {
    pub arg: ValueId,
    #[attr(dense = "i64")]
    pub cases: Attr,
    #[name = "defaultRegion"]
    pub default_region: RegionId,
    #[name = "caseRegions"]
    pub case_regions: Vec<RegionId>,
}

// 没有 custom 形式
impl crate::IRParse<'_> for SwitchOp {}

impl crate::IRPrint for SwitchOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
