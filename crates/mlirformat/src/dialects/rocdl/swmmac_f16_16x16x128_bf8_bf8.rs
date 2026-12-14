use super::*;

#[mlir::op(
    "rocdl.swmmac.f16.16x16x128.bf8.bf8",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<AnyInteger>(a), LLVM_ScalarOrVectorOf<AnyInteger>(b), LLVM_ScalarOrVectorOf<F16>(c), I32(index), LLVM_ScalarOrVectorOf<F16>(res), I1Attr(reuse_a), I1Attr(reuse_b))
)]
pub struct SwmmacF1616x16x128Bf8Bf8Op {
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
