use super::*;

/// `arm.sve.masked.subf`（上游 `arm_sve.masked.subf`）：带掩码的浮点减：掩码为假的元素取 `src1`
#[mlir::op(
    "arm.sve.masked.subf",
    format = "$mask `,` $src1 `,` $src2 attr-dict `:` type($mask) `,` type($res)",
    traits(AllTypesMatch(src1, src2, res), ScalableVectorOfAnyRank<I1>(mask), ScalableVectorOfAnyRank<AnyFloat>(src1, src2, res), MaskMatchesOperands(mask, src1))
)]
pub struct SveMaskedSubFOp {
    pub mask: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
