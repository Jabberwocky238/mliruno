use super::*;

/// `arm.sve.usmmla`（上游 `arm_sve.usmmla`）：无符号 × 有符号 8 位整数矩阵乘累加（`usmmla`）
#[mlir::op(
    "arm.sve.usmmla",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(src1, src2), AllTypesMatch(acc, dst), ScalableVectorOfLengthAndType<4, I32>(acc, dst), ScalableVectorOfLengthAndType<16, I8>(src1, src2))
)]
pub struct SveUsmmlaOp {
    pub acc: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub dst: Type<'static>,
}
