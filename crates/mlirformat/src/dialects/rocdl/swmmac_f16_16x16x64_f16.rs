use super::*;

#[mlir::op(
    "rocdl.swmmac.f16.16x16x64.f16",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<F16>(a), LLVM_ScalarOrVectorOf<F16>(b), LLVM_ScalarOrVectorOf<F16>(c), I32(index), LLVM_ScalarOrVectorOf<F16>(res), I1Attr(sign_a), I1Attr(sign_b), I1Attr(reuse_a), I1Attr(reuse_b))
)]
pub struct SwmmacF1616x16x64F16Op {
    #[name = "signA"]
    #[attr(default = "false")]
    pub sign_a: Option<Attribute<'static>>,
    pub a: ValueId,
    #[name = "signB"]
    #[attr(default = "false")]
    pub sign_b: Option<Attribute<'static>>,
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
