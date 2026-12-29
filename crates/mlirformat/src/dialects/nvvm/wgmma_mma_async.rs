use super::*;

#[mlir::op(
    "nvvm.wgmma.mma_async",
    format = "$descriptorA `,` $descriptorB `,` $inouts `,` $shape `,` `D` `[` $typeD `,` $scaleD (`,` $satfinite^)? `]` `,` `A` `[` $typeA `,` $scaleA `,` $layoutA `]` `,` `B` `[` $typeB `,` $scaleB `,` $layoutB `]` attr-dict `:` type($inouts) `->` type($results)",
    traits(LLVM_AnyStruct(inouts), I64(descriptor_a, descriptor_b), LLVM_AnyStruct(results), WgmmaMmaAsync(shape, type_a, type_b, type_d, scale_a, scale_b, layout_a, layout_b, satfinite, results))
)]
pub struct WgmmaMmaAsyncOp {
    pub inouts: ValueId,
    #[name = "descriptorA"]
    #[dtype(is = i64)]
    pub descriptor_a: ValueId,
    #[name = "descriptorB"]
    #[dtype(is = i64)]
    pub descriptor_b: ValueId,
    pub shape: MMAShape,
    #[name = "typeA"]
    pub type_a: WGMMATypes,
    #[name = "typeB"]
    pub type_b: WGMMATypes,
    #[name = "typeD"]
    pub type_d: WGMMATypes,
    #[name = "scaleD"]
    pub scale_d: WGMMAScaleOut,
    #[name = "scaleA"]
    pub scale_a: WGMMAScaleIn,
    #[name = "scaleB"]
    pub scale_b: WGMMAScaleIn,
    #[name = "layoutA"]
    pub layout_a: MMALayout,
    #[name = "layoutB"]
    pub layout_b: MMALayout,
    pub satfinite: Option<MMAIntOverflow>,
    pub results: Ty,
}
