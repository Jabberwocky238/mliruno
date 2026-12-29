use super::*;

/// Performs weight stationary convolution MMA operation on 5th-gen tensor cores
#[mlir::op(
    "nvvm.tcgen05.mma.ws",
    format = "$matrixD `,` $matrixA `,` $matrixB `,` $idesc `,` $enableInputD (`,` $zeroColMask^)? attr-dict `:` `(` type(operands) `)`",
    traits(LLVM_PointerInAddressSpace<6>(matrix_d), AnyTypeOf<(LLVM_PointerInAddressSpace<6>, I64)>(matrix_a), I64(matrix_b), I32(idesc), I1(enable_input_d), I64(zero_col_mask))
)]
pub struct Tcgen05MMAWsOp {
    pub kind: Tcgen05MMAKind,
    #[name = "collectorBBuffer"]
    #[attr(default = "b0")]
    pub collector_b_buffer: Option<Tcgen05MMACollectorBBuffer>,
    #[name = "collectorOp"]
    #[attr(default = "discard")]
    pub collector_op: Option<Tcgen05MMACollectorOp>,
    #[name = "matrixD"]
    pub matrix_d: ValueId,
    #[name = "matrixA"]
    pub matrix_a: ValueId,
    #[name = "matrixB"]
    pub matrix_b: ValueId,
    pub idesc: ValueId,
    #[name = "enableInputD"]
    pub enable_input_d: ValueId,
    #[name = "zeroColMask"]
    pub zero_col_mask: Option<ValueId>,
}
