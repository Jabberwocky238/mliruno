use super::*;

/// `arm.sve.sdot`（上游 `arm_sve.sdot`）：有符号点积（`sdot`）
#[mlir::op(
    "arm.sve.sdot",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(src1, src2), AllTypesMatch(acc, dst))
)]
pub struct SveSdotOp {
    pub acc: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub dst: Type<'static>,
}
