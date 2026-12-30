use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 逐元素位检验：缺 `Elementwise`
#[mlir::op(
    "test.ew_no_elementwise",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable, SameOperandsAndResultType)
)]
pub struct EwNoElementwise {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
