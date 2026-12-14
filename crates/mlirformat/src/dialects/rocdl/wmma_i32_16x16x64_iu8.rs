use super::*;

#[mlir::op(
    "rocdl.wmma.i32.16x16x64.iu8",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<AnyInteger>(a), LLVM_ScalarOrVectorOf<AnyInteger>(b), LLVM_ScalarOrVectorOf<AnyInteger>(c), LLVM_ScalarOrVectorOf<AnyInteger>(res), I1Attr(sign_a), I1Attr(sign_b), I1Attr(reuse_a), I1Attr(reuse_b), I1Attr(clamp))
)]
pub struct WmmaI3216x16x64Iu8Op {
    #[name = "signA"]
    #[attr(default = "false")]
    pub sign_a: Option<Attribute<'static>>,
    pub a: ValueId,
    #[name = "signB"]
    #[attr(default = "false")]
    pub sign_b: Option<Attribute<'static>>,
    pub b: ValueId,
    pub c: ValueId,
    #[name = "reuseA"]
    #[attr(default = "false")]
    pub reuse_a: Option<Attribute<'static>>,
    #[name = "reuseB"]
    #[attr(default = "false")]
    pub reuse_b: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub clamp: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
