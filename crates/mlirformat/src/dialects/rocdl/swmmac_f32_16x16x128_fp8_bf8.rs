use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.swmmac.f32.16x16x128.fp8.bf8",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<AnyInteger>(a), LLVM_ScalarOrVectorOf<AnyInteger>(b), LLVM_ScalarOrVectorOf<F32>(c), I32(index), LLVM_ScalarOrVectorOf<F32>(res), I1Attr(reuse_a), I1Attr(reuse_b))
)]
pub struct SwmmacF3216x16x128Fp8Bf8Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub index: ValueId,
    #[name = "reuseA"]
    #[attr(default = "false")]
    pub reuse_a: Option<Attr>,
    #[name = "reuseB"]
    #[attr(default = "false")]
    pub reuse_b: Option<Attr>,
    pub res: Ty,
}
