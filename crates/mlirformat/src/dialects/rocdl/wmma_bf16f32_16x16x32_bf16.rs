use super::*;

#[mlir::op(
    "rocdl.wmma.bf16f32.16x16x32.bf16",
    format = "$a `,` $b `,` $c `,` `modC` `=` $modC attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<BF16>(a), LLVM_ScalarOrVectorOf<BF16>(b), LLVM_ScalarOrVectorOf<F32>(c), LLVM_ScalarOrVectorOf<BF16>(res), I1Attr(reuse_a), I1Attr(reuse_b))
)]
pub struct WmmaBf16f3216x16x32Bf16Op {
    pub a: ValueId,
    pub b: ValueId,
    #[name = "modC"]
    #[attr(dialect = "rocdl<wmma_c_modifier", default = "none")]
    pub mod_c: Option<Attribute<'static>>,
    pub c: ValueId,
    #[name = "reuseA"]
    #[attr(default = "false")]
    pub reuse_a: Option<Attribute<'static>>,
    #[name = "reuseB"]
    #[attr(default = "false")]
    pub reuse_b: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
