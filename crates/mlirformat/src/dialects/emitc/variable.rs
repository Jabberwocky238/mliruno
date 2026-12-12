use super::*;

/// Variable operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "emitc.variable",
    generic_only
)]
pub struct VariableOp {
    pub value: Attribute<'static>,
    pub result: Type<'static>,
}
