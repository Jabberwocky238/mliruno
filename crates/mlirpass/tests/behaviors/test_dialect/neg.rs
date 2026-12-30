use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// trait 位 `IsIdempotent`（一元）：`f(f(x)) → f(x)`
#[mlir::op(
    "test.neg",
    format = "$input attr-dict `:` type($result)",
    traits(IsIdempotent, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Neg {
    pub input: ValueId,
    pub result: Ty,
}
