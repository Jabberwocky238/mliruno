use super::*;

/// `arm.sve.masked.divi_unsigned`（上游 `arm_sve.masked.divi_unsigned`）：带掩码的无符号整数除：掩码为假的元素取 `src1`
#[mlir::op(
    "arm.sve.masked.divi_unsigned",
    format = "$mask `,` $src1 `,` $src2 attr-dict `:` type($mask) `,` type($res)",
    traits(AllTypesMatch(src1, src2, res), ScalableVectorOfAnyRank<I1>(mask), ScalableVectorOfAnyRank<(I8, I16, I32, I64)>(src1, src2, res), MaskMatchesOperands(mask, src1))
)]
pub struct SveMaskedDivIUOp {
    pub mask: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
