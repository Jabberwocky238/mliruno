use super::*;

/// `arm.sve.masked.mulf`（上游 `arm_sve.masked.mulf`）：带掩码的浮点乘：掩码为假的元素取 `src1`
#[mlir::op(
    "arm.sve.masked.mulf",
    format = "$mask `,` $src1 `,` $src2 attr-dict `:` type($mask) `,` type($res)",
    traits(IsCommutative, AllTypesMatch(src1, src2, res), ScalableVectorOfAnyRank<I1>(mask), ScalableVectorOfAnyRank<AnyFloat>(src1, src2, res), MaskMatchesOperands(mask, src1))
)]
pub struct SveMaskedMulFOp {
    pub mask: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
