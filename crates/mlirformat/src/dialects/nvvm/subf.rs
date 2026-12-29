use super::*;

use mlircontext::Attr;

/// Performs floating point subtraction of the given arguments `lhs` and `rhs`
#[mlir::op(
    "nvvm.subf",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(BoolAttr(ftz), AnyTypeOf<(F16, BF16, F32, F64, VectorOfLengthAndType<2, (F16, BF16, F32, F64)>)>(lhs, rhs, res), Pure, SameOperandsAndResultType, AddSubF(rnd, sat, ftz, res))
)]
pub struct SubFOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(default = "none")]
    pub rnd: Option<FPRoundingMode>,
    #[attr(default = "none")]
    pub sat: Option<SaturationMode>,
    #[attr(default = "false")]
    pub ftz: Option<Attr>,
    pub res: Ty,
}
