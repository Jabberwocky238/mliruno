use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 值域收窄的 op（行为"整数范围"由测试登记：结果落在 [0, 7]）
#[mlir::op(
    "test.clamp",
    format = "$input attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Clamp {
    pub input: ValueId,
    pub result: Ty,
}
