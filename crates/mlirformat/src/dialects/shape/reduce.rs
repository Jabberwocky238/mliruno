use super::*;

/// Returns an expression reduced over a shape or extent tensor
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "shape.reduce",
    generic_only,
    traits(SingleBlock)
)]
pub struct ReduceOp {
    pub shape: ValueId,
    #[name = "initVals"]
    pub init_vals: Vec<ValueId>,
    pub result: Vec<Type<'static>>,
    pub region: RegionId,
}
