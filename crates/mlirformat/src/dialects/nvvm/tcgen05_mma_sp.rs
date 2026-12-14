use super::*;

/// Performs MMA operation with sparse A matrix on 5th-gen tensor cores
#[mlir::op(
    "nvvm.tcgen05.mma.sp",
    format = "$matrixD `,` $matrixA `,` $matrixB `,` $idesc `,` $enableInputD `,` $sparseMetadata (`scale` `=` $scaleInputD^)? (`mask` `=` $disableOutputLane^)? attr-dict `:` `(` type(operands) `)`",
    traits(LLVM_PointerInAddressSpace<6>(matrix_d), AnyTypeOf<(LLVM_PointerInAddressSpace<6>, I64)>(matrix_a), I64(matrix_b), I32(idesc), I1(enable_input_d), LLVM_PointerInAddressSpace<6>(sparse_metadata), I64(scale_input_d), FixedVectorOfLengthAndType<4, I32, 8>(disable_output_lane), AttrSizedOperandSegments, Tcgen05Mma(cta_group, collector_op, a_shift, matrix_a, disable_output_lane))
)]
pub struct Tcgen05MMASparseOp {
    #[attr(dialect = "nvvm.tcgen05_mma_kind")]
    pub kind: Attribute<'static>,
    #[name = "ctaGroup"]
    #[attr(dialect = "nvvm.cta_group")]
    pub cta_group: Attribute<'static>,
    #[name = "collectorOp"]
    #[attr(dialect = "nvvm.tcgen05_mma_collectorop", default = "<DISCARD>")]
    pub collector_op: Option<Attribute<'static>>,
    #[name = "aShift"]
    pub a_shift: bool,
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
    #[name = "scaleInputD"]
    pub scale_input_d: Option<ValueId>,
    #[name = "disableOutputLane"]
    pub disable_output_lane: Option<ValueId>,
}
