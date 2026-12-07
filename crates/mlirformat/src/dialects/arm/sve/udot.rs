use super::*;

/// `arm.sve.udot`（上游 `arm_sve.udot`）：无符号点积（`udot`）
#[mlir::op(
    "arm.sve.udot",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(src1, src2), AllTypesMatch(acc, dst))
)]
pub struct SveUdotOp {
    pub acc: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub dst: Type<'static>,
}
