use super::*;

use mlircontext::Attr;

/// Constant operation
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "emitc.constant",
    traits(ConstantLike)
)]
pub struct ConstantOp {
    pub value: Attr,
    pub result: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for ConstantOp {}

impl crate::IRPrint for ConstantOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
