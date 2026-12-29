use mlircontext::ValueId;

use crate::dialects::aarch64::Gpr;
use crate::mlir;

#[mlir::op(
    "t.madd",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)"
)]
pub struct Madd {
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    #[dtype]
    pub rd: Gpr,
}
