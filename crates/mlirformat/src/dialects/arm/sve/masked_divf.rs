use super::*;

/// `arm.sve.masked.divf`（上游 `arm_sve.masked.divf`）：带掩码的浮点除：掩码为假的元素取 `src1`
#[mlir::op(
    "arm.sve.masked.divf",
    format = "$mask `,` $src1 `,` $src2 attr-dict `:` type($mask) `,` type($res)",
    traits(AllTypesMatch(src1, src2, res), ScalableVectorOfAnyRank<I1>(mask), ScalableVectorOfAnyRank<AnyFloat>(src1, src2, res), MaskMatchesOperands(mask, src1))
)]
pub struct SveMaskedDivFOp {
    pub mask: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
