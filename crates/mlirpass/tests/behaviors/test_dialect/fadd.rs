use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 浮点加（行为"可按道做"由测试登记）
#[mlir::op(
    "test.fadd",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct FAdd {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
