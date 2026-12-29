use super::*;

/// Do-while operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "emitc.do",
    traits(HasRecursiveMemoryEffects, NoTerminator)
)]
pub struct DoOp {
    #[name = "bodyRegion"]
    pub body_region: RegionId,
    #[name = "conditionRegion"]
    pub condition_region: RegionId,
}

// 没有 custom 形式
impl crate::IRParse<'_> for DoOp {}

impl crate::IRPrint for DoOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
