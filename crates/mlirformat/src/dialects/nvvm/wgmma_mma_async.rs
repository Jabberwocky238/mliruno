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
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'static>,
    #[name = "typeA"]
    #[attr(dialect = "nvvm.wgmma_type")]
    pub type_a: Attribute<'static>,
    #[name = "typeB"]
    #[attr(dialect = "nvvm.wgmma_type")]
    pub type_b: Attribute<'static>,
    #[name = "typeD"]
    #[attr(dialect = "nvvm.wgmma_type")]
    pub type_d: Attribute<'static>,
    #[name = "scaleD"]
    #[attr(dialect = "nvvm.wgmma_scale_out")]
    pub scale_d: Attribute<'static>,
    #[name = "scaleA"]
    #[attr(dialect = "nvvm.wgmma_scale_in")]
    pub scale_a: Attribute<'static>,
    #[name = "scaleB"]
    #[attr(dialect = "nvvm.wgmma_scale_in")]
    pub scale_b: Attribute<'static>,
    #[name = "layoutA"]
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout_a: Attribute<'static>,
    #[name = "layoutB"]
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout_b: Attribute<'static>,
    #[attr(dialect = "nvvm.mma_int_overflow")]
    pub satfinite: Option<Attribute<'static>>,
    pub results: Type<'static>,
}
