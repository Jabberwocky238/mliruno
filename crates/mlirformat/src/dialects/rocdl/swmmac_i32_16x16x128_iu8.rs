use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.swmmac.i32.16x16x128.iu8",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<AnyInteger>(a), LLVM_ScalarOrVectorOf<AnyInteger>(b), LLVM_ScalarOrVectorOf<AnyInteger>(c), I32(index), LLVM_ScalarOrVectorOf<AnyInteger>(res), I1Attr(sign_a), I1Attr(sign_b), I1Attr(reuse_a), I1Attr(reuse_b), I1Attr(clamp))
)]
pub struct SwmmacI3216x16x128Iu8Op {
    #[name = "signA"]
    #[attr(default = "false")]
    pub sign_a: Option<Attr>,
    pub a: ValueId,
    #[name = "signB"]
    #[attr(default = "false")]
    pub sign_b: Option<Attr>,
    pub b: ValueId,
    pub c: ValueId,
    pub index: ValueId,
    #[name = "reuseA"]
    #[attr(default = "false")]
    pub reuse_a: Option<Attr>,
    #[name = "reuseB"]
    #[attr(default = "false")]
    pub reuse_b: Option<Attr>,
    #[attr(default = "false")]
    pub clamp: Option<Attr>,
    pub res: Ty,
}
