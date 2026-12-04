#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The warpgroup (128 threads) level matrix multiply and accumulate operation
/// has either of the following forms, where matrix D is called accumulator:
///   D = A * B + D
///   D = A * B, where the input from accumulator D is disabled.
///
/// Supported shapes:
/// ```text
/// |--------------|--------------|------------|--------------|---------------|
/// |              |              |            |              |f16+=e4m3*e4m3 |
/// |              |              |            |              |f16+=e5m2*e5m2 |
/// |f32+=tf32*tf32|f16+=f16 *f16 | s32+=s8*s8 |s32 += b1 * b1|f16+=e5m2*e4m3 |
/// |              |f32+=f16 *f16 | s32+=u8*u8 |              |f16+=e4m3*e5m2 |
/// |              |f32+=bf16*bf16| s32+=u8*u8 |              |f16+=e4m3*e5m2 |
/// |              |f32+=bf16*bf16| s32+=s8*u8 |              |f32+=e4m3*e4m3 |
/// |              |              | s32+=u8*s8 |              |f32+=e5m2*e5m2 |
/// |              |              |            |              |f32+=e4m3*e5m2 |
/// |              |              |            |              |f32+=e4m3*e5m2 |
/// |--------------|--------------|------------|--------------|---------------|
/// |   .m64n8k8   |  .m64n8k16   | .m64n8k32  | .m64n8k256   | .m64n8k32     |
/// |   .m64n16k8  |  .m64n16k16  | .m64n16k32 | .m64n16k256  | .m64n16k32    |
/// |   .m64n24k8  |  .m64n24k16  | .m64n24k32 | .m64n24k256  | .m64n24k32    |
/// |   .m64n32k8  |  .m64n32k16  | .m64n32k32 | .m64n32k256  | .m64n32k32    |
/// |   .m64n40k8  |  .m64n40k16  | .m64n48k32 | .m64n48k256  | .m64n40k32    |
/// |   .m64n48k8  |  .m64n48k16  | .m64n64k32 | .m64n64k256  | .m64n48k32    |
/// |   .m64n56k8  |  .m64n56k16  | .m64n80k32 | .m64n80k256  | .m64n56k32    |
/// |   .m64n64k8  |  .m64n64k16  | .m64n96k32 | .m64n96k256  | .m64n64k32    |
/// |   .m64n72k8  |  .m64n72k16  | .m64n112k32| .m64n112k256 | .m64n72k32    |
/// |   .m64n80k8  |  .m64n80k16  | .m64n128k32| .m64n128k256 | .m64n80k32    |
/// |   .m64n88k8  |  .m64n88k16  | .m64n144k32| .m64n144k256 | .m64n88k32    |
/// |   .m64n96k8  |  .m64n96k16  | .m64n160k32| .m64n160k256 | .m64n96k32    |
/// |   .m64n104k8 |  .m64n104k16 | .m64n176k32| .m64n176k256 | .m64n104k32   |
/// |   .m64n112k8 |  .m64n112k16 | .m64n192k32| .m64n192k256 | .m64n112k32   |
/// |   .m64n120k8 |  .m64n120k16 | .m64n208k32| .m64n208k256 | .m64n120k32   |
/// |   .m64n128k8 |  .m64n128k16 | .m64n224k32| .m64n224k256 | .m64n128k32   |
/// |   .m64n136k8 |  .m64n136k16 | .m64n240k32| .m64n240k256 | .m64n136k32   |
/// |   .m64n144k8 |  .m64n144k16 | .m64n256k32| .m64n256k256 | .m64n144k32   |
/// |   .m64n152k8 |  .m64n152k16 |            |              | .m64n152k32   |
/// |   .m64n160k8 |  .m64n160k16 |            |              | .m64n160k32   |
/// |   .m64n168k8 |  .m64n168k16 |            |              | .m64n168k32   |
/// |   .m64n176k8 |  .m64n176k16 |            |              | .m64n176k32   |
/// |   .m64n184k8 |  .m64n184k16 |            |              | .m64n184k32   |
/// |   .m64n192k8 |  .m64n192k16 |            |              | .m64n192k32   |
/// |   .m64n200k8 |  .m64n200k16 |            |              | .m64n200k32   |
/// |   .m64n208k8 |  .m64n208k16 |            |              | .m64n208k32   |
/// |   .m64n216k8 |  .m64n216k16 |            |              | .m64n216k32   |
/// |   .m64n224k8 |  .m64n224k16 |            |              | .m64n224k32   |
/// |   .m64n232k8 |  .m64n232k16 |            |              | .m64n232k32   |
/// |   .m64n240k8 |  .m64n240k16 |            |              | .m64n240k32   |
/// |   .m64n248k8 |  .m64n248k16 |            |              | .m64n248k32   |
/// |   .m64n256k8 |  .m64n256k16 |            |              | .m64n256k32   |
/// |--------------|--------------|------------|--------------|---------------|
/// ```
///
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#asynchronous-warpgroup-level-matrix-instructions)
#[mlir::op("nvvm.wgmma.mma_async", format = "$descriptorA `,` $descriptorB `,` $inouts `,` $shape `,` `D` `[` $typeD `,` $scaleD (`,` $satfinite^)? `]` `,` `A` `[` $typeA `,` $scaleA `,` $layoutA `]` `,` `B` `[` $typeB `,` $scaleB `,` $layoutB `]` attr-dict `:` type($inouts) `->` type($results)", results(results), ods("typeA" = C::DialectCases("nvvm.wgmma_type", Pick::OneOf(&["f16", "tf32", "u8", "s8", "b1", "bf16", "e4m3", "e5m2", "f32", "s32"])), "typeB" = C::DialectCases("nvvm.wgmma_type", Pick::OneOf(&["f16", "tf32", "u8", "s8", "b1", "bf16", "e4m3", "e5m2", "f32", "s32"])), "typeD" = C::DialectCases("nvvm.wgmma_type", Pick::OneOf(&["f16", "tf32", "u8", "s8", "b1", "bf16", "e4m3", "e5m2", "f32", "s32"])), "scaleD" = C::DialectCases("nvvm.wgmma_scale_out", Pick::OneOf(&["zero", "one"])), "scaleA" = C::DialectCases("nvvm.wgmma_scale_in", Pick::OneOf(&["one", "neg"])), "scaleB" = C::DialectCases("nvvm.wgmma_scale_in", Pick::OneOf(&["one", "neg"])), "layoutA" = C::DialectCases("nvvm.mma_layout", Pick::OneOf(&["row", "col"])), "layoutB" = C::DialectCases("nvvm.mma_layout", Pick::OneOf(&["row", "col"])), "satfinite" = C::DialectCases("nvvm.mma_int_overflow", Pick::OneOf(&["satfinite", "wrapped"]))), kinds(operands = [K::Any, K::Integer, K::Integer]))]
pub struct WgmmaMmaAsyncOp<'a> {
    #[slot(inouts_ty)]
    pub inouts: ValueId,
    #[slot(descriptor_a_ty, name = "descriptorA")]
    pub descriptor_a: ValueId,
    #[slot(descriptor_b_ty, name = "descriptorB")]
    pub descriptor_b: ValueId,
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'a>,
    #[attr(name = "typeA", dialect = "nvvm.wgmma_type")]
    pub type_a: Attribute<'a>,
    #[attr(name = "typeB", dialect = "nvvm.wgmma_type")]
    pub type_b: Attribute<'a>,
    #[attr(name = "typeD", dialect = "nvvm.wgmma_type")]
    pub type_d: Attribute<'a>,
    #[attr(name = "scaleD", dialect = "nvvm.wgmma_scale_out")]
    pub scale_d: Attribute<'a>,
    #[attr(name = "scaleA", dialect = "nvvm.wgmma_scale_in")]
    pub scale_a: Attribute<'a>,
    #[attr(name = "scaleB", dialect = "nvvm.wgmma_scale_in")]
    pub scale_b: Attribute<'a>,
    #[attr(name = "layoutA", dialect = "nvvm.mma_layout")]
    pub layout_a: Attribute<'a>,
    #[attr(name = "layoutB", dialect = "nvvm.mma_layout")]
    pub layout_b: Attribute<'a>,
    #[attr(dialect = "nvvm.mma_int_overflow")]
    pub satfinite: Option<Attribute<'a>>,
    pub inouts_ty: Type<'a>,
    #[dtype(is = i64)]
    pub descriptor_a_ty: Type<'a>,
    #[dtype(is = i64)]
    pub descriptor_b_ty: Type<'a>,
    pub results: Type<'a>,
}
