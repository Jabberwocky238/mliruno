use super::*;

#[mlir::op(
    "rocdl.wmma.f16.16x16x128.fp8_fp8",
    format = "$a `,` $b `,` $c `,` `modC` `=` $modC attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<AnyInteger>(a), LLVM_ScalarOrVectorOf<AnyInteger>(b), LLVM_ScalarOrVectorOf<F16>(c), LLVM_ScalarOrVectorOf<F16>(res), I1Attr(reuse_a), I1Attr(reuse_b))
)]
pub struct WmmaF1616x16x128Fp8Fp8Op {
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
