use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 逐元素位检验：缺 `Scalarizable`
#[mlir::op(
    "test.ew_no_scalarizable",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Elementwise, NoMemoryEffect, Tensorizable, Vectorizable, SameOperandsAndResultType)
)]
pub struct EwNoScalarizable {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
