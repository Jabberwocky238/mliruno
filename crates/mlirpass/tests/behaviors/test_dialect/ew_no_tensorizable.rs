use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 逐元素位检验：缺 `Tensorizable`
#[mlir::op(
    "test.ew_no_tensorizable",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Elementwise, NoMemoryEffect, Scalarizable, Vectorizable, SameOperandsAndResultType)
)]
pub struct EwNoTensorizable {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
