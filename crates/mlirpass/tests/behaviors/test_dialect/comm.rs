use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// trait 位 `IsCommutative`：常量操作数挪到最后
#[mlir::op(
    "test.comm",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(IsCommutative, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Comm {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
