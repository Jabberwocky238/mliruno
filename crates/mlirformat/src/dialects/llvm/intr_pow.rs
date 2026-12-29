use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.pow",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct PowOp {
    pub a: ValueId,
    pub b: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    pub res: Ty,
}
