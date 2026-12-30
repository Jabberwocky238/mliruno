use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 逐元素位检验：缺 `Vectorizable`
#[mlir::op(
    "test.ew_no_vectorizable",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, SameOperandsAndResultType)
)]
pub struct EwNoVectorizable {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
