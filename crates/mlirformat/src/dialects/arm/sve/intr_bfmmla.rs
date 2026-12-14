use super::*;

/// `arm.sve.intr.bfmmla`（上游 `arm_sve.intr.bfmmla`）：BFloat16 矩阵乘累加（`bfmmla`）
#[mlir::op(
    "arm.sve.intr.bfmmla",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(src1, src2), AllTypesMatch(acc, res), ScalableVectorOfLengthAndType<4, F32>(acc, res), ScalableVectorOfLengthAndType<8, BF16>(src1, src2))
)]
pub struct SveBfmmlaOp {
    pub acc: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
