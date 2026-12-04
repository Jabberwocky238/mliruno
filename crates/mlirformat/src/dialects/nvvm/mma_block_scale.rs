#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mma.block_scale`: cooperative matrix-multiply and accumulate with block scaling
///
/// The `nvvm.mma.block_scale` operation collectively performs the operation
/// `D = matmul(A * SF_A, B * SF_B) + C` using all threads in a warp.
///
/// A, B, C and D are dense matrices and SF_A and SF_B are scaling factors.
/// Dimensions of SF_A and SF_B are based on scale vector sizes (x1, x2, x4),
/// and the data type must be either ue8m0 or ue4m3.
///
/// All the threads in the warp must execute the same `mma.block_scale` operation.
///
/// This operation follows the same design pattern as `nvvm.mma.sync`, with additional
/// scaling operands for both A and B matrices.
///
/// Example:
/// ```mlir
/// %d = nvvm.mma.block_scale A[%a0, %a1] B[%b0, %b1] C[%c0, %c1]
///                           scaleA[%scaleAData, %byteIdA, %threadIdA]
///                           scaleB[%scaleBData, %byteIdB, %threadIdB]
///                           {shape = #nvvm.shape<m = 16, n = 8, k = 64>,
///                            multiplicandAPtxType = #nvvm.mma_type<e2m1>,
///                            multiplicandBPtxType = #nvvm.mma_type<e2m1>,
///                            scaleVecSize = #nvvm.scale_vec_size<x2>,
///                            blockScaleFormat = #nvvm.block_scale_format<ue8m0>,
///                            kind = #nvvm.block_scale_kind<mxf4nvf4>}
///     : (vector<4xf16>, vector<2xf16>, vector<2xf32>) -> !llvm.struct<(f32, f32)>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("nvvm.mma.block_scale", results(res), traits(AttrSizedOperandSegments), ods("multiplicandAPtxType" = C::DialectCases("nvvm.mma_type", Pick::OneOf(&["f16", "f32", "tf32", "bf16", "s8", "u8", "s32", "s4", "u4", "b1", "f64", "e4m3", "e5m2", "e3m2", "e2m3", "e2m1"])), "multiplicandBPtxType" = C::DialectCases("nvvm.mma_type", Pick::OneOf(&["f16", "f32", "tf32", "bf16", "s8", "u8", "s32", "s4", "u4", "b1", "f64", "e4m3", "e5m2", "e3m2", "e2m3", "e2m1"])), "scaleVecSize" = C::DialectCases("nvvm.scale_vec_size", Pick::OneOf(&["x1", "x2", "x4"])), "blockScaleFormat" = C::DialectCases("nvvm.block_scale_format", Pick::OneOf(&["ue8m0", "ue4m3"])), "kind" = C::DialectCases("nvvm.block_scale_kind", Pick::OneOf(&["mxf8f6f4", "mxf4", "mxf4nvf4"]))))]
pub struct MmaBlockScaleOp<'a> {
    #[slot(operand_a_ty, name = "operandA")]
    pub operand_a: Vec<ValueId>,
    #[slot(operand_b_ty, name = "operandB")]
    pub operand_b: Vec<ValueId>,
    #[slot(operand_c_ty, name = "operandC")]
    pub operand_c: Vec<ValueId>,
    #[slot(scale_a_data_ty, name = "scaleAData")]
    pub scale_a_data: ValueId,
    #[slot(byte_id_a_ty, name = "byteIdA")]
    pub byte_id_a: ValueId,
    #[slot(thread_id_a_ty, name = "threadIdA")]
    pub thread_id_a: ValueId,
    #[slot(scale_b_data_ty, name = "scaleBData")]
    pub scale_b_data: ValueId,
    #[slot(byte_id_b_ty, name = "byteIdB")]
    pub byte_id_b: ValueId,
    #[slot(thread_id_b_ty, name = "threadIdB")]
    pub thread_id_b: ValueId,
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'a>,
    #[attr(name = "multiplicandAPtxType", dialect = "nvvm.mma_type")]
    pub multiplicand_a_ptx_type: Option<Attribute<'a>>,
    #[attr(name = "multiplicandBPtxType", dialect = "nvvm.mma_type")]
    pub multiplicand_b_ptx_type: Option<Attribute<'a>>,
    #[attr(name = "scaleVecSize", dialect = "nvvm.scale_vec_size")]
    pub scale_vec_size: Attribute<'a>,
    #[attr(name = "blockScaleFormat", dialect = "nvvm.block_scale_format")]
    pub block_scale_format: Attribute<'a>,
    #[attr(dialect = "nvvm.block_scale_kind")]
    pub kind: Attribute<'a>,
    pub operand_a_ty: Vec<Type<'a>>,
    pub operand_b_ty: Vec<Type<'a>>,
    pub operand_c_ty: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub scale_a_data_ty: Type<'a>,
    #[dtype(is = i16)]
    pub byte_id_a_ty: Type<'a>,
    #[dtype(is = i16)]
    pub thread_id_a_ty: Type<'a>,
    #[dtype(is = i32)]
    pub scale_b_data_ty: Type<'a>,
    #[dtype(is = i16)]
    pub byte_id_b_ty: Type<'a>,
    #[dtype(is = i16)]
    pub thread_id_b_ty: Type<'a>,
    pub res: Type<'a>,
}
