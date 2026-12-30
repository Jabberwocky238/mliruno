use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 条件可推测，但没有行为实现：不可推测
#[mlir::op(
    "test.cond",
    format = "$input attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Cond {
    pub input: ValueId,
    pub result: Ty,
}
