use super::*;

/// Execute the region
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "shape.assuming",
    traits(HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct AssumingOp {
    pub witness: ValueId,
    pub results: Vec<Ty>,
    #[name = "doRegion"]
    pub do_region: RegionId,
}

// 没有 custom 形式
impl crate::IRParse<'_> for AssumingOp {}

impl crate::IRPrint for AssumingOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
