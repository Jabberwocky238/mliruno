use super::*;

/// `arm.sve.ummla`（上游 `arm_sve.ummla`）：无符号 8 位整数矩阵乘累加（`ummla`）
#[mlir::op(
    "arm.sve.ummla",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(src1, src2), AllTypesMatch(acc, dst), ScalableVectorOfLengthAndType<4, I32>(acc, dst), ScalableVectorOfLengthAndType<16, I8>(src1, src2))
)]
pub struct SveUmmlaOp {
    pub acc: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub dst: Type<'static>,
}
