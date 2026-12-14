use super::*;

/// `arm.sve.masked.subi`（上游 `arm_sve.masked.subi`）：带掩码的整数减：掩码为假的元素取 `src1`
#[mlir::op(
    "arm.sve.masked.subi",
    format = "$mask `,` $src1 `,` $src2 attr-dict `:` type($mask) `,` type($res)",
    traits(AllTypesMatch(src1, src2, res), ScalableVectorOfAnyRank<I1>(mask), ScalableVectorOfAnyRank<(I8, I16, I32, I64)>(src1, src2, res), MaskMatchesOperands(mask, src1))
)]
pub struct SveMaskedSubIOp {
    pub mask: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
