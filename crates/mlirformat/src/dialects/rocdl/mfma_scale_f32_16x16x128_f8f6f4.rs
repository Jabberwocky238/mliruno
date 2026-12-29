use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.mfma.scale.f32.16x16x128.f8f6f4",
    format = "$a `,` $b `,` $c `,` $cbsz `,` $blgp `,` $opselA `,` $scaleA `,` $opselB `,` $scaleB attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_VectorOf<I32>(a), LLVM_VectorOf<I32>(b), LLVM_VectorOf<F32>(c), I32(scale_a), I32(scale_b), LLVM_ScalarOrVectorOf<F32>(res), I32Attr(opsel_a), I32Attr(opsel_b))
)]
pub struct MfmaScaleF3216x16x128F8f6f4Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(dialect = "rocdl<matrix_format")]
    pub cbsz: Attr,
    #[attr(dialect = "rocdl<matrix_format")]
    pub blgp: Attr,
    #[name = "opselA"]
    #[attr(int = "i32")]
    pub opsel_a: Attr,
    #[name = "scaleA"]
    pub scale_a: ValueId,
    #[name = "opselB"]
    #[attr(int = "i32")]
    pub opsel_b: Attr,
    #[name = "scaleB"]
    pub scale_b: ValueId,
    pub res: Ty,
}
