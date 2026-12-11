use super::*;

/// Performs weight stationary convolution MMA with sparse A matrix on 5th-gen tensor cores
#[mlir::op(
    "nvvm.tcgen05.mma.ws.sp",
    format = "$matrixD `,` $matrixA `,` $matrixB `,` $idesc `,` $enableInputD `,` $sparseMetadata (`,` $zeroColMask^)? attr-dict `:` `(` type(operands) `)`"
)]
pub struct Tcgen05MMAWsSparseOp {
    #[attr(dialect = "nvvm.tcgen05_mma_kind")]
    pub kind: Attribute<'static>,
    #[name = "collectorBBuffer"]
    #[attr(dialect = "nvvm.tcgen05_mma_collectorb", default = "<B0>")]
    pub collector_b_buffer: Option<Attribute<'static>>,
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
    #[name = "zeroColMask"]
    pub zero_col_mask: Option<ValueId>,
}
