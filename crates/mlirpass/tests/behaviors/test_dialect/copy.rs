use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 原样传值的 op（行为"整数范围"由测试登记：结果范围同操作数）
#[mlir::op(
    "test.copy",
    format = "$input attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Copy {
    pub input: ValueId,
    pub result: Ty,
}
