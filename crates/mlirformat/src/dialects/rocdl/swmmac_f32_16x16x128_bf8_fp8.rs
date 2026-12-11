use super::*;

#[mlir::op(
    "rocdl.swmmac.f32.16x16x128.bf8.fp8",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type(operands, $res)"
)]
pub struct SwmmacF3216x16x128Bf8Fp8Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub index: ValueId,
    #[name = "reuseA"]
    #[attr(default = "false")]
    pub reuse_a: Option<Attribute<'static>>,
    #[name = "reuseB"]
    #[attr(default = "false")]
    pub reuse_b: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
