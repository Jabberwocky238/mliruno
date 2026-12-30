use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// trait 位 `IsTerminator`（带结果、无副作用，只为看 CSE 认不认这一位）
#[mlir::op(
    "test.term",
    format = "$input attr-dict `:` type($result)",
    traits(IsTerminator, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Term {
    pub input: ValueId,
    pub result: Ty,
}
