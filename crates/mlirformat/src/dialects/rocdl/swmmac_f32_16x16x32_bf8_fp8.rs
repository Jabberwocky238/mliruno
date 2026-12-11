use super::*;

#[mlir::op(
    "rocdl.swmmac.f32.16x16x32.bf8.fp8",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type(operands, $res)"
)]
pub struct SwmmacF3216x16x32Bf8Fp8Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub index: ValueId,
    pub res: Type<'static>,
}
