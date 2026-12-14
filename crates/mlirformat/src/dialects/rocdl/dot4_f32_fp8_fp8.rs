use super::*;

#[mlir::op(
    "rocdl.dot4.f32.fp8.fp8",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(a), I32(b), F32(c), F32(res))
)]
pub struct Dot4F32Fp8Fp8Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub res: Type<'static>,
}
