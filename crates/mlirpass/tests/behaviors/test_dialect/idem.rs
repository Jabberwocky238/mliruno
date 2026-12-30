use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// trait 位 `IsIdempotent`（二元）：`f(x, x) → x`
#[mlir::op(
    "test.idem",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(IsIdempotent, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Idem {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
