use super::*;

/// `arm.neon.intr.smull`（上游 `arm_neon.intr.smull`）：有符号长乘（`smull`）：结果元素位宽是输入的两倍
#[mlir::op(
    "arm.neon.intr.smull",
    format = "$a `,` $b attr-dict `:` type($a) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(a, b), VectorOfLengthAndType<8, (I8, I16, I32), 4, 2>(a, b), VectorOfLengthAndType<8, (I16, I32, I64), 4, 2>(res), SmullWidened(a, res))
)]
pub struct NeonSmullOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
