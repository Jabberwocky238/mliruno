use super::*;

/// `arm.sme.zero`（上游 `arm_sme.zero`）：清零的 ZA 瓦片
#[mlir::op(
    "arm.sme.zero",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<SMETile>(res))
)]
pub struct SmeZeroOp {
    pub res: Type<'static>,
}
