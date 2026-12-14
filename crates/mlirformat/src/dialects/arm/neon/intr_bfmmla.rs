use super::*;

/// `arm.neon.intr.bfmmla`（上游 `arm_neon.intr.bfmmla`）：BFloat16 矩阵乘累加（`bfmmla`）
#[mlir::op(
    "arm.neon.intr.bfmmla",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(src1, src2), AllTypesMatch(acc, res), NeonVectorOfLength<4, F32>(acc, res), NeonVectorOfLength<8, BF16>(src1, src2))
)]
pub struct NeonBfmmlaOp {
    pub acc: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
