use super::*;

use mlircontext::Attr;

/// Performs floating point fused multiply-add operation with support for mixed precision operands
#[mlir::op(
    "nvvm.fma",
    format = "$a `,` $b `,` $c attr-dict `:` type($a)",
    traits(BoolAttr(ftz, relu, oob), AnyTypeOf<(F16, BF16, F32, F64, VectorOfLengthAndType<2, (F16, BF16, F32, F64)>)>(a, b, c, res), Pure, SameOperandsAndResultType, Fma(rnd, sat, ftz, relu, oob, res))
)]
pub struct FmaOp {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub rnd: FPRoundingMode,
    #[attr(default = "none")]
    pub sat: Option<SaturationMode>,
    #[attr(default = "false")]
    pub ftz: Option<Attr>,
    #[attr(default = "false")]
    pub relu: Option<Attr>,
    #[attr(default = "false")]
    pub oob: Option<Attr>,
    pub res: Ty,
}
