use mlircontext::{Ty, ValueId};

use crate::mlir;

/// `Pure` = `AlwaysSpeculatableImplTrait` + `NoMemoryEffect`（宏里展开成两位）
#[mlir::op(
    "t.neg",
    format = "$x attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct Neg {
    pub x: ValueId,
    pub result: Ty,
}
