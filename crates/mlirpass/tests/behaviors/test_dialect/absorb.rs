use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 吸收元样的 op：右操作数是常量时结果就是它（折叠出常量，要靠物化做成 op）
#[mlir::op(
    "test.absorb",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Absorb {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
