use super::*;

/// `arm.sve.sdot`（上游 `arm_sve.sdot`）：有符号点积（`sdot`）
#[mlir::op(
    "arm.sve.sdot",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(src1, src2), AllTypesMatch(acc, dst), ScalableVectorOfLengthAndType<4, (I32, I64), 2>(acc, dst), ScalableVectorOfLengthAndType<16, (I8, I16), 8>(src1, src2))
)]
pub struct SveSdotOp {
    pub acc: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub dst: Type<'static>,
}
