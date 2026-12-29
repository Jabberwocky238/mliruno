use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.maxnum",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct MaxNumOp {
    pub a: ValueId,
    pub b: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    pub res: Ty,
}
