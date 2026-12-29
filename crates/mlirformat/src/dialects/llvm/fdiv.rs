use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.fdiv",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct FDivOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    pub res: Ty,
}
