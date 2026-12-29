use super::*;

/// Member of pointer operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "emitc.member_of_ptr"
)]
pub struct MemberOfPtrOp {
    pub member: String,
    pub operand: ValueId,
    pub result: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for MemberOfPtrOp {}

impl crate::IRPrint for MemberOfPtrOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
