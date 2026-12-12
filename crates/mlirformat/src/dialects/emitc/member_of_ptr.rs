use super::*;

/// Member of pointer operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "emitc.member_of_ptr",
    generic_only
)]
pub struct MemberOfPtrOp {
    pub member: String,
    pub operand: ValueId,
    pub result: Type<'static>,
}
