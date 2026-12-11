use super::*;

#[mlir::op(
    "rocdl.wmma.f32.16x16x16.bf16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)"
)]
pub struct WmmaF3216x16x16Bf16Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub res: Type<'static>,
}
