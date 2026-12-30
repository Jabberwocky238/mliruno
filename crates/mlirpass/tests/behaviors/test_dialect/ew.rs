use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 逐元素位检验：四个逐元素位都有
#[mlir::op(
    "test.ew",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable, SameOperandsAndResultType)
)]
pub struct Ew {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
