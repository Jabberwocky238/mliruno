use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.wmma.scale16.f32.16x16x128.f8f6f4",
    format = "$a `,` $b `,` $c `,` $scaleA `,` $scaleB `,` `fmtA` `=` $fmtA `,` `fmtB` `=` $fmtB `,` `modC` `=` $modC `,` `scaleAType` `=` $scaleAType `,` `fmtScaleA` `=` $fmtScaleA `,` `scaleBType` `=` $scaleBType `,` `fmtScaleB` `=` $fmtScaleB attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<AnyInteger>(a), LLVM_ScalarOrVectorOf<AnyInteger>(b), LLVM_ScalarOrVectorOf<F32>(c), I64(scale_a), I64(scale_b), LLVM_ScalarOrVectorOf<F32>(res), I1Attr(reuse_a), I1Attr(reuse_b))
)]
pub struct WmmaScale16F3216x16x128F8f6f4Op {
    #[name = "fmtA"]
    #[attr(dialect = "rocdl<matrix_format", default = "fp8_e4m3")]
    pub fmt_a: Option<Attr>,
    pub a: ValueId,
    #[name = "fmtB"]
    #[attr(dialect = "rocdl<matrix_format", default = "fp8_e4m3")]
    pub fmt_b: Option<Attr>,
    pub b: ValueId,
    #[name = "modC"]
    #[attr(dialect = "rocdl<wmma_c_modifier", default = "none")]
    pub mod_c: Option<Attr>,
    pub c: ValueId,
    #[name = "scaleAType"]
    #[attr(dialect = "rocdl<wmma_matrix_scale", default = "row0")]
    pub scale_a_type: Option<Attr>,
    #[name = "fmtScaleA"]
    #[attr(dialect = "rocdl<wmma_matrix_scale_format", default = "e8")]
    pub fmt_scale_a: Option<Attr>,
    #[name = "scaleA"]
    pub scale_a: ValueId,
    #[name = "scaleBType"]
    #[attr(dialect = "rocdl<wmma_matrix_scale", default = "row0")]
    pub scale_b_type: Option<Attr>,
    #[name = "fmtScaleB"]
    #[attr(dialect = "rocdl<wmma_matrix_scale_format", default = "e8")]
    pub fmt_scale_b: Option<Attr>,
    #[name = "scaleB"]
    pub scale_b: ValueId,
    #[name = "reuseA"]
    #[attr(default = "false")]
    pub reuse_a: Option<Attr>,
    #[name = "reuseB"]
    #[attr(default = "false")]
    pub reuse_b: Option<Attr>,
    pub res: Ty,
}
