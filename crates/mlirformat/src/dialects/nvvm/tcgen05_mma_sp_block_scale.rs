use super::*;

/// Performs block scaled MMA operation with sparse A matrix on 5th-gen tensor cores
#[mlir::op(
    "nvvm.tcgen05.mma.sp.block_scale",
    format = "$matrixD `,` $matrixA `,` $matrixB `,` $idesc `,` $enableInputD `,` $sparseMetadata `,` $scaleA `,` $scaleB attr-dict `:` `(` type(operands) `)`",
    traits(LLVM_PointerInAddressSpace<6>(matrix_d), AnyTypeOf<(LLVM_PointerInAddressSpace<6>, I64)>(matrix_a), I64(matrix_b), I32(idesc), I1(enable_input_d), LLVM_PointerInAddressSpace<6>(sparse_metadata, scale_a, scale_b), Tcgen05MmaBlockScale(kind, block_scale))
)]
pub struct Tcgen05MMASparseBlockScaleOp {
    #[attr(dialect = "nvvm.tcgen05_mma_kind")]
    pub kind: Attribute<'static>,
    #[name = "ctaGroup"]
    #[attr(dialect = "nvvm.cta_group")]
    pub cta_group: Attribute<'static>,
    #[name = "blockScale"]
    #[attr(dialect = "nvvm.tcgen05_mma_block_scale", default = "<DEFAULT>")]
    pub block_scale: Option<Attribute<'static>>,
    #[name = "collectorOp"]
    #[attr(dialect = "nvvm.tcgen05_mma_collectorop", default = "<DISCARD>")]
    pub collector_op: Option<Attribute<'static>>,
    #[name = "matrixD"]
    pub matrix_d: ValueId,
    #[name = "matrixA"]
    pub matrix_a: ValueId,
    #[name = "matrixB"]
    pub matrix_b: ValueId,
    pub idesc: ValueId,
    #[name = "enableInputD"]
    pub enable_input_d: ValueId,
    #[name = "sparseMetadata"]
    pub sparse_metadata: ValueId,
    #[name = "scaleA"]
    pub scale_a: ValueId,
    #[name = "scaleB"]
    pub scale_b: ValueId,
}
