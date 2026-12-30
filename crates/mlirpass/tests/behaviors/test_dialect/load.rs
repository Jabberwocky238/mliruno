use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 读槽
#[mlir::op(
    "test.load",
    format = "$slot attr-dict `:` type($result)",
    traits(SameOperandsAndResultType)
)]
pub struct Load {
    pub slot: ValueId,
    pub result: Ty,
}
