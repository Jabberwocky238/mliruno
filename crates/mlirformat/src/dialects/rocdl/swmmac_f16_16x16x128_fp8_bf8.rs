use super::*;

#[mlir::op(
    "rocdl.swmmac.f16.16x16x128.fp8.bf8",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type(operands, $res)"
)]
pub struct SwmmacF1616x16x128Fp8Bf8Op {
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
