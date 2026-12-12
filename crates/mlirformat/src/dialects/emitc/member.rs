use super::*;

/// Member operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "emitc.member",
    generic_only
)]
pub struct MemberOp {
    pub member: String,
    pub operand: ValueId,
    pub result: Type<'static>,
}
