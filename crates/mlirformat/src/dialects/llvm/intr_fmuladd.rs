use super::*;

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
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
