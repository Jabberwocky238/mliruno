use super::*;

/// Execute the region
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "shape.assuming",
    generic_only,
    traits(HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct AssumingOp {
    pub witness: ValueId,
    pub results: Vec<Type<'static>>,
    #[name = "doRegion"]
    pub do_region: RegionId,
}
