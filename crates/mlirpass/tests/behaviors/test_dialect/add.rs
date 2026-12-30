use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 加法样的 op（行为"组合运算"由测试登记成整数加）
#[mlir::op(
    "test.add",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Add {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
