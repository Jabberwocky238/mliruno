use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// trait 位 `AlwaysSpeculatableImplTrait`：不登记任何行为也可推测
#[mlir::op(
    "test.always",
    format = "$input attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct Always {
    pub input: ValueId,
    pub result: Ty,
}
