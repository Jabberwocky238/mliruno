use super::*;

/// If-then-else operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "emitc.if",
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

// 没有 custom 形式
impl crate::IRParse<'_> for IfOp {}

impl crate::IRPrint for IfOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
