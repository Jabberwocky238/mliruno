use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.fmuladd",
    format = "`(` $a `,` $b `,` $c `)` attr-dict `:` functional-type($a $b $c, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct FMulAddOp {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    pub res: Ty,
}
