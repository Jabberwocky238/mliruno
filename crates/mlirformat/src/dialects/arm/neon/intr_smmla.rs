use super::*;

/// `arm.neon.intr.smmla`（上游 `arm_neon.intr.smmla`）：有符号 8 位整数矩阵乘累加（`smmla`）
#[mlir::op(
    "arm.neon.intr.smmla",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(src1, src2), AllTypesMatch(acc, res), NeonVectorOfLength<4, I32>(acc, res), NeonVectorOfLength<16, I8>(src1, src2))
)]
pub struct NeonSmmlaOp {
    pub acc: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
