#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.mma.block_scale`: Performs block scaled MMA operation on 5th-gen tensor cores
///
/// The `tcgen05.mma.block_scale` operation is an asynchronous tensor core instruction
/// that performs matrix multiplication, accumulation with block scaling in a
/// single fused operation. It targets 5th-generation tensor cores, providing
/// developers with fine-grained control over execution and scheduling.
///
/// ```text
/// D = (A * scale_a)  * (B * scale_b)`      // if `enableInputD` is false
/// D = (A * scale_a)  * (B * scale_b) + D`
/// ```
///
/// where:
/// - A is an M x (K / 2) matrix in tensor memory or described using shared memory descriptor
/// - B is a K x N matrix described using shared memory descriptor
/// - D is an M x N accumulator matrix in tensor memory
/// - `scale_a` and `scale_b` are matrices in tensor memory used to scale `A` and `B` respectively
///
/// The `shared memory descriptor` can be generated using `tcgen05.mma_smem_desc` Op
///
/// - `idesc` is a 32 bit value representing the [Instruction Descriptor](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-instruction-descriptor)
///
/// Required Attributes:
/// - `kind` is a Tcgen05MMAKind attribute restricted to mxf8f6f4, mxf4, or mxf4nvf4
///
/// - `ctaGroup` specifies CTA group configuration
///   * cta_1: MMA will be performed on the current thread's CTA
///   * cta_2: MMA will be performed on the current thread and it's peer CTA
///
/// Default Attributes:
/// - collectorOp is a Tcgen05MMACollectorOp attribute with matrix A as the collector buffer
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-mma-instructions-mma)
#[mlir::op("nvvm.tcgen05.mma.block_scale", format = "$matrixD `,` $matrixA `,` $matrixB `,` $idesc `,` $enableInputD `,` $scaleA `,` $scaleB attr-dict `:` `(` qualified(type($matrixD)) `,` qualified(type($matrixA)) `,` qualified(type($matrixB)) `,` qualified(type($idesc)) `,` qualified(type($enableInputD)) `,` qualified(type($scaleA)) `,` qualified(type($scaleB)) `)`", traits(NVVMRequiresSM = [1002, 1012, 1102]), ods("kind" = C::DialectCases("nvvm.tcgen05_mma_kind", Pick::OneOf(&["mxf8f6f4", "mxf4", "mxf4nvf4"])), "ctaGroup" = C::DialectCases("nvvm.cta_group", Pick::OneOf(&["cta_1", "cta_2"])), "blockScale" = C::DialectCases("nvvm.tcgen05_mma_block_scale", Pick::OneOf(&["default", "block16", "block32"])), "collectorOp" = C::DialectCases("nvvm.tcgen05_mma_collectorop", Pick::OneOf(&["discard", "lastuse", "fill", "use"]))), kinds(operands = [K::Any, K::Any, K::Integer, K::Integer, K::Integer, K::Any, K::Any]))]
pub struct Tcgen05MMABlockScaleOp<'a> {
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
    #[slot(scale_a_ty, name = "scaleA")]
    pub scale_a: ValueId,
    #[slot(scale_b_ty, name = "scaleB")]
    pub scale_b: ValueId,
    #[attr(dialect = "nvvm.tcgen05_mma_kind")]
    pub kind: Attribute<'a>,
    #[attr(name = "ctaGroup", dialect = "nvvm.cta_group")]
    pub cta_group: Attribute<'a>,
    #[attr(name = "blockScale", dialect = "nvvm.tcgen05_mma_block_scale", default = "<default>")]
    pub block_scale: Option<Attribute<'a>>,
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
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub scale_a_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub scale_b_ty: Type<'a>,
}
