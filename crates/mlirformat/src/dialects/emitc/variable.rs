use super::*;

use mlircontext::Attr;

/// Variable operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "emitc.variable"
)]
pub struct VariableOp {
    pub value: Attr,
    pub result: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VariableOp {}

impl crate::IRPrint for VariableOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
