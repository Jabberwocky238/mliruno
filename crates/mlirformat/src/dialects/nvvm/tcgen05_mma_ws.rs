#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.mma.ws`: Performs weight stationary convolution MMA operation on 5th-gen tensor cores
///
/// The `tcgen05.mma.ws` operation is an asynchronous tensor core instruction
/// that performs weight stationary convolution matrix multiplication, accumulation
/// in a single fused operation. It targets 5th-generation tensor cores, providing
/// developers with fine-grained control over execution, and scheduling.
///
/// ```text
/// D = A * B`      // if `enableInputD` is false
/// D = A * B + D`  // otherwise
/// ```
///
/// where:
/// - A is an `M x K` matrix in tensor memory or described using shared memory descriptor
/// - B is a `K x N` matrix described using shared memory descriptor
/// - D is an `M x N` accumulator matrix in tensor memory
///
/// The `shared memory descriptor` can be generated using `tcgen05.mma_smem_desc` Op
///
/// - idesc is a 32-bit value representing the [Instruction Descriptor](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-instruction-descriptor)
///
/// Optional Operands:
/// - zeroColMask is a 64 bit value representing the [Zero-column mask descriptor](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-zero-column-mask-descriptor)
///
/// Required Attributes:
/// - `kind` is a Tcgen05MMAKind attribute
///
/// Default Valued Attributes:
/// - collectorBBuffer specifies collector buffer for matrix B: b0 (default), b1, b2, b3
///
/// - collectorOp is a Tcgen05MMACollectorOp attribute with matrix B as the collector buffer
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-mma-instructions-mma-ws)
#[mlir::op("nvvm.tcgen05.mma.ws", format = "$matrixD `,` $matrixA `,` $matrixB `,` $idesc `,` $enableInputD (`,` $zeroColMask^)? attr-dict `:` `(` type($matrixD, $matrixA, $matrixB, $idesc, $enableInputD, $zeroColMask) `)`", traits(NVVMRequiresSM = [1002, 1012, 1102]), ods("kind" = C::DialectCases("nvvm.tcgen05_mma_kind", Pick::OneOf(&["f16", "tf32", "f8f6f4", "i8"])), "collectorBBuffer" = C::DialectCases("nvvm.tcgen05_mma_collectorb", Pick::OneOf(&["b0", "b1", "b2", "b3"])), "collectorOp" = C::DialectCases("nvvm.tcgen05_mma_collectorop", Pick::OneOf(&["discard", "lastuse", "fill", "use"]))))]
pub struct Tcgen05MMAWsOp<'a> {
    #[slot(matrix_d_ty, name = "matrixD")]
    pub matrix_d: ValueId,
    #[slot(matrix_a_ty, name = "matrixA")]
    pub matrix_a: ValueId,
    #[slot(matrix_b_ty, name = "matrixB")]
    pub matrix_b: ValueId,
    #[slot(idesc_ty)]
    pub idesc: ValueId,
    #[slot(enable_input_d_ty, name = "enableInputD")]
    pub enable_input_d: ValueId,
    #[slot(zero_col_mask_ty, name = "zeroColMask")]
    pub zero_col_mask: Vec<ValueId>,
    #[attr(dialect = "nvvm.tcgen05_mma_kind")]
    pub kind: Attribute<'a>,
    #[attr(name = "collectorBBuffer", dialect = "nvvm.tcgen05_mma_collectorb", default = "<b0>")]
    pub collector_b_buffer: Option<Attribute<'a>>,
    #[attr(name = "collectorOp", dialect = "nvvm.tcgen05_mma_collectorop", default = "<discard>")]
    pub collector_op: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub matrix_d_ty: Type<'a>,
    pub matrix_a_ty: Type<'a>,
    #[dtype(is = i64)]
    pub matrix_b_ty: Type<'a>,
    #[dtype(is = i32)]
    pub idesc_ty: Type<'a>,
    #[dtype(is = i1)]
    pub enable_input_d_ty: Type<'a>,
    #[dtype(is = i64)]
    pub zero_col_mask_ty: Type<'a>,
}
