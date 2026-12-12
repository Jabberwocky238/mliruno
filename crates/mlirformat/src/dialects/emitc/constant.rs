use super::*;

/// Constant operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "emitc.constant",
    generic_only,
    traits(ConstantLike)
)]
pub struct ConstantOp {
    pub value: Attribute<'static>,
    pub result: Type<'static>,
}
