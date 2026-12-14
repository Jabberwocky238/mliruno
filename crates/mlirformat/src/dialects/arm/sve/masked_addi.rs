use super::*;

/// `arm.sve.masked.addi`（上游 `arm_sve.masked.addi`）：带掩码的整数加：掩码为假的元素取 `src1`
#[mlir::op(
    "arm.sve.masked.addi",
    format = "$mask `,` $src1 `,` $src2 attr-dict `:` type($mask) `,` type($res)",
    traits(IsCommutative, AllTypesMatch(src1, src2, res), ScalableVectorOfAnyRank<I1>(mask), ScalableVectorOfAnyRank<(I8, I16, I32, I64)>(src1, src2, res), MaskMatchesOperands(mask, src1))
)]
pub struct SveMaskedAddIOp {
    pub mask: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
