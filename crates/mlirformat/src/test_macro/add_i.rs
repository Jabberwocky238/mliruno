use mlircontext::{Ty, ValueId};

use crate::mlir;
use super::Overflow;

#[mlir::op(
    "t.addi",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    traits(IsCommutative, SameOperandsAndResultType)
)]
pub struct AddI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(default = "none")]
    pub overflow_flags: Overflow,
    pub result: Ty,
}
