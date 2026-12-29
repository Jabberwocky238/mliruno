use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.vector.reduce.fminimum",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceFMinimumOp {
    #[name = "in"]
    pub in_: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    pub res: Ty,
}
