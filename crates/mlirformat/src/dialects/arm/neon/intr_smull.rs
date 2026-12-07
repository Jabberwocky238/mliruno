use super::*;

/// `arm.neon.intr.smull`（上游 `arm_neon.intr.smull`）：有符号长乘（`smull`）：结果元素位宽是输入的两倍
#[mlir::op(
    "arm.neon.intr.smull",
    format = "$a `,` $b attr-dict `:` type($a) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(a, b))
)]
pub struct NeonSmullOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
