use super::*;

/// `arm.neon.intr.sdot`（上游 `arm_neon.intr.sdot`）：有符号 8 位点积（`sdot`）
#[mlir::op(
    "arm.neon.intr.sdot",
    format = "$a `,` $b `,` $c attr-dict `:` type($b) `,` type($c) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(b, c), AllTypesMatch(a, res), VectorOfLengthAndType<4, I32, 2>(a, res), VectorOfLengthAndType<16, I8, 8>(b, c), SdotResult(b, res))
)]
pub struct NeonSdotOp {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub res: Type<'static>,
}
