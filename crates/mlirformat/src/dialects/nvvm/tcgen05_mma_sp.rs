#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.mma.sp`: Performs MMA operation with sparse A matrix on 5th-gen tensor cores
///
/// The `tcgen05.mma.sp` operation is an asynchronous tensor core instruction
/// that performs matrix multiplication, accumulation with sparse `A` matrix in
/// a single fused operation. It targets 5th-generation tensor cores, providing
/// developers with fine-grained control over execution and scheduling.
///
/// ```text
/// D = A * B + (D * 2^ -scaleInputD)    // if `scaleInputD` is provided
/// D = A * B                            // if `enableInputD` is false
/// D = A * B + D                        // otherwise
/// ```
///
/// where:
/// - A is an `M x (K / 2)` matrix in tensor memory or described using shared memory descriptor
/// - B is a `K x N` matrix described using shared memory descriptor
/// - D is an `M x N` accumulator matrix in tensor memory
/// - sparseMetadata located in tensor memory specifies the mapping of the `K / 2`
/// non-zero elements to the K elements before performing the MMA operation
///
/// Other attributes and operands are similar to that of tcgen05.mma Op
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-mma-instructions-mma-sp)
#[mlir::op("nvvm.tcgen05.mma.sp", format = "$matrixD `,` $matrixA `,` $matrixB `,` $idesc `,` $enableInputD `,` $sparseMetadata (`scale` `=` $scaleInputD^)? (`mask` `=` $disableOutputLane^)? attr-dict `:` `(` type($matrixD, $matrixA, $matrixB, $idesc, $enableInputD, $sparseMetadata, $scaleInputD, $disableOutputLane) `)`", traits(AttrSizedOperandSegments, NVVMRequiresSM = [1002, 1012, 1102]), ods("kind" = C::DialectCases("nvvm.tcgen05_mma_kind", Pick::OneOf(&["f16", "tf32", "f8f6f4", "i8"])), "ctaGroup" = C::DialectCases("nvvm.cta_group", Pick::OneOf(&["cta_1", "cta_2"])), "collectorOp" = C::DialectCases("nvvm.tcgen05_mma_collectorop", Pick::OneOf(&["discard", "lastuse", "fill", "use"])), "aShift" = C::Unit))]
pub struct Tcgen05MMASparseOp<'a> {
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
    #[slot(sparse_metadata_ty, name = "sparseMetadata")]
    pub sparse_metadata: ValueId,
    #[slot(scale_input_d_ty, name = "scaleInputD")]
    pub scale_input_d: Vec<ValueId>,
    #[slot(disable_output_lane_ty, name = "disableOutputLane")]
    pub disable_output_lane: Vec<ValueId>,
    #[attr(dialect = "nvvm.tcgen05_mma_kind")]
    pub kind: Attribute<'a>,
    #[attr(name = "ctaGroup", dialect = "nvvm.cta_group")]
    pub cta_group: Attribute<'a>,
    #[attr(name = "collectorOp", dialect = "nvvm.tcgen05_mma_collectorop", default = "<discard>")]
    pub collector_op: Option<Attribute<'a>>,
    #[attr(name = "aShift")]
    pub a_shift: bool,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub matrix_d_ty: Type<'a>,
    pub matrix_a_ty: Type<'a>,
    #[dtype(is = i64)]
    pub matrix_b_ty: Type<'a>,
    #[dtype(is = i32)]
    pub idesc_ty: Type<'a>,
    #[dtype(is = i1)]
    pub enable_input_d_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub sparse_metadata_ty: Type<'a>,
    #[dtype(is = i64)]
    pub scale_input_d_ty: Type<'a>,
    pub disable_output_lane_ty: Vec<Type<'a>>,
}
