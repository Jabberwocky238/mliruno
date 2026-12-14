use super::*;

/// `arm.sve.udot`（上游 `arm_sve.udot`）：无符号点积（`udot`）
#[mlir::op(
    "arm.sve.udot",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(src1, src2), AllTypesMatch(acc, dst), ScalableVectorOfLengthAndType<4, (I32, I64), 2>(acc, dst), ScalableVectorOfLengthAndType<16, (I8, I16), 8>(src1, src2))
)]
pub struct SveUdotOp {
    pub acc: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub dst: Type<'static>,
}
