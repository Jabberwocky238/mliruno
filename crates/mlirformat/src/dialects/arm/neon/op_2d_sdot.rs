use super::*;

/// `arm.neon.2d.sdot`（上游 `arm_neon.2d.sdot`）：二维形式的有符号点积（`sdot`，下降前的高层形式）
#[mlir::op(
    "arm.neon.2d.sdot",
    format = "$a `,` $b `,` $c attr-dict `:` type($b) `,` type($c) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(b, c), AllTypesMatch(a, res), VectorOfLengthAndType<4, I32, 2>(a, res), VectorOfLengthAndType<16, I8, 8>(b, c), Sdot2dShapes(a, b))
)]
pub struct Neon2dSdotOp {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub res: Type<'static>,
}
