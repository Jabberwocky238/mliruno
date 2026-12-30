use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 除法样的 op：条件可推测（行为"可推测执行"由测试登记：除数是非零常量时可推测）
#[mlir::op(
    "test.div",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Div {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
