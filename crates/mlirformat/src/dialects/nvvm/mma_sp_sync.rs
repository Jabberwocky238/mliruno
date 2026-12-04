#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mma.sp.sync`: cooperative sparse matrix-multiply and accumulate
///
/// The `nvvm.mma.sp.sync` operation collectively performs the sparse operation
/// `D = matmul(A_sparse, B) + C` using all threads in a warp.
///
/// This operation is similar to `nvvm.mma.sync` but with structured sparsity
/// in the A operand. The sparsity follows the 2:4 structured sparse pattern
/// where 2 out of every 4 elements are non-zero.
///
/// All the threads in the warp must execute the same `mma.sp.sync` operation.
///
/// The `sparseMetadata` operand provides the sparsity indices that indicate
/// which elements in the A operand are non-zero. The `sparsitySelector`
/// controls how the indices are distributed among threads in the warp and
/// should typically be 0 or 1.
///
/// The optional `orderedMetadata` attribute specifies the metadata ordering:
/// - Absence (default): Uses standard sparse metadata ordering
/// - Presence: Uses ordered metadata (PTX ISA 8.5+, sm_90+)
///
/// The optional `kind` attribute specifies mixed-precision modes for FP8 operations:
/// - `f8f6f4`: Enables e3m2, e2m3, e2m1 FP8 types and f16 accumulator (PTX ISA 8.7+, sm_90+)
/// - Only valid with ordered metadata and m16n8k64 shape
///
/// The shapes, layouts, and data types follow the same constraints as the
/// regular `nvvm.mma.sync` operation, but the A operand contains only the
/// non-zero elements in compressed format.
///
/// Example:
/// ```mlir
/// %d = nvvm.mma.sp.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1]
///                       sparseMetadata[%meta] selector[%sel]
///                       {shape = {k = 32 : i32, m = 16 : i32, n = 8 : i32}}
///     : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
///
/// // With ordered metadata:
/// %d = nvvm.mma.sp.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1]
///                       sparseMetadata[%meta] selector[%sel]
///                       {orderedMetadata, shape = {k = 32 : i32, m = 16 : i32, n = 8 : i32}}
///     : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("nvvm.mma.sp.sync", results(res), traits(AttrSizedOperandSegments), ods("intOverflowBehavior" = C::DialectCases("nvvm.mma_int_overflow", Pick::OneOf(&["satfinite", "wrapped"])), "multiplicandAPtxType" = C::DialectCases("nvvm.mma_type", Pick::OneOf(&["f16", "f32", "tf32", "bf16", "s8", "u8", "s32", "s4", "u4", "b1", "f64", "e4m3", "e5m2", "e3m2", "e2m3", "e2m1"])), "multiplicandBPtxType" = C::DialectCases("nvvm.mma_type", Pick::OneOf(&["f16", "f32", "tf32", "bf16", "s8", "u8", "s32", "s4", "u4", "b1", "f64", "e4m3", "e5m2", "e3m2", "e2m3", "e2m1"])), "orderedMetadata" = C::Unit, "kind" = C::DialectCases("nvvm.mma_kind", Pick::OneOf(&["f8f6f4"]))), types("sparseMetadata" = Tp::Int(Some(32), Some(Sign::Signless)), "sparsitySelector" = Tp::Int(Some(32), Some(Sign::Signless)), "res" = Tp::Dialect("llvm.struct")))]
pub struct MmaSpOp<'a> {
    #[slot(operand_a_ty, name = "operandA")]
    pub operand_a: Vec<ValueId>,
    #[slot(operand_b_ty, name = "operandB")]
    pub operand_b: Vec<ValueId>,
    #[slot(operand_c_ty, name = "operandC")]
    pub operand_c: Vec<ValueId>,
    #[slot(sparse_metadata_ty, name = "sparseMetadata")]
    pub sparse_metadata: ValueId,
    #[slot(sparsity_selector_ty, name = "sparsitySelector")]
    pub sparsity_selector: ValueId,
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'a>,
    #[attr(name = "intOverflowBehavior", dialect = "nvvm.mma_int_overflow")]
    pub int_overflow_behavior: Option<Attribute<'a>>,
    #[attr(name = "multiplicandAPtxType", dialect = "nvvm.mma_type")]
    pub multiplicand_a_ptx_type: Option<Attribute<'a>>,
    #[attr(name = "multiplicandBPtxType", dialect = "nvvm.mma_type")]
    pub multiplicand_b_ptx_type: Option<Attribute<'a>>,
    #[attr(name = "orderedMetadata")]
    pub ordered_metadata: bool,
    #[attr(dialect = "nvvm.mma_kind")]
    pub kind: Option<Attribute<'a>>,
    pub operand_a_ty: Vec<Type<'a>>,
    pub operand_b_ty: Vec<Type<'a>>,
    pub operand_c_ty: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub sparse_metadata_ty: Type<'a>,
    #[dtype(is = i32)]
    pub sparsity_selector_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mma_sp_sync_upstream {
            input: r#"llvm.func @nvvm_mma_sp_m16n8k16_f16_f32(
    %a0: vector<2xf16>, %a1: vector<2xf16>,
    %b0: vector<2xf16>, %b1: vector<2xf16>,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {shape = #nvvm.shape<m = 16, n = 8, k = 16>}
      : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_mma_sp_m16n8k16_f16_f32(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1] B[%arg2, %arg3] C[%arg4, %arg5, %arg6, %arg7] sparseMetadata[%arg8] selector[%0] {shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_sp_sync_cover_0 {
            input: r#"llvm.func @nvvm_mma_sp_ordered_m16n8k16_f16_f32(
    %a0: vector<2xf16>, %a1: vector<2xf16>,
    %b0: vector<2xf16>, %b1: vector<2xf16>,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 16>}
      : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_mma_sp_ordered_m16n8k16_f16_f32(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1] B[%arg2, %arg3] C[%arg4, %arg5, %arg6, %arg7] sparseMetadata[%arg8] selector[%0] {orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_ordered_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 4, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_sp_sync_cover_1 {
            input: r#"llvm.func @nvvm_mma_sp_m16n8k32_s8_s32(
    %a0: i32, %a1: i32,
    %b0: i32, %b1: i32,
    %c0: i32, %c1: i32, %c2: i32, %c3: i32,
    %meta: i32) -> !llvm.struct<(i32, i32, i32, i32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>,
       multiplicandAPtxType = #nvvm.mma_type<s8>,
       multiplicandBPtxType = #nvvm.mma_type<s8>,
       shape = #nvvm.shape<m = 16, n = 8, k = 32>}
      : (i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
  llvm.return %res : !llvm.struct<(i32, i32, i32, i32)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_mma_sp_m16n8k32_s8_s32(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32) -> !llvm.struct<(i32, i32, i32, i32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1] B[%arg2, %arg3] C[%arg4, %arg5, %arg6, %arg7] sparseMetadata[%arg8] selector[%0] {intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>, shape = #nvvm.shape<m = 16, n = 8, k = 32>} : (i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    llvm.return %1 : !llvm.struct<(i32, i32, i32, i32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i32, i32, i32, i32)> (i32, i32, i32, i32, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k32_s8_s32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>, operandSegmentSizes = array<i32: 2, 2, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 32>}> : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    "llvm.return"(%1) : (!llvm.struct<(i32, i32, i32, i32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_sp_sync_cover_2 {
            input: r#"llvm.func @nvvm_mma_sp_kind_m16n8k64_e4m3_f32(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e4m3>,
       multiplicandBPtxType = #nvvm.mma_type<e4m3>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e4m3_f32(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9, %arg10, %arg11] sparseMetadata[%arg12] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e4m3_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %0) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, operandSegmentSizes = array<i32: 4, 4, 4, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_sp_sync_cover_3 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @nvvm_mma_sp_m16n8k16_f16_f32(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1] B[%arg2, %arg3] C[%arg4, %arg5, %arg6, %arg7] sparseMetadata[%arg8] selector[%0] {shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mma_sp_sync_cover_4 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"bad_optional_access was thrown in -fno-exceptions modePLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x0000000105121d74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x000000010511f3f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x0000000105122850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  libsystem_pthread.dylib  0x000000018975f8d8 pthread_kill + 296
5  libsystem_c.dylib        0x0000000189665978 abort + 148
6  libc++.1.dylib           0x00000001896955dc std::__1::__libcpp_verbose_abort(char const*, ...) + 92
7  mlir-opt                 0x000000010516cecc bool std::__1::__lexicographical_compare[abi:nqn210106]<unsigned long long const, std::__1::__identity, std::__1::__identity, std::__1::__less<void, void>, 0>(unsigned long long const*, unsigned long long const*, unsigned long long const*, unsigned long long const*, std::__1::__less<void, void>&, std::__1::__identity&, std::__1::__identity&) + 0
8  mlir-opt                 0x0000000107f52bc0 mlir::NVVM::MmaSpOp::verify() + 9220
9  mlir-opt                 0x00000001082539d8 mlir::Op<mlir::NVVM::MmaSpOp, mlir::OpTrait::ZeroRegions, mlir::OpTrait::OneResult, mlir::OpTrait::OneTypedResult<mlir::Type>::Impl, mlir::OpTrait::ZeroSuccessors, mlir::OpTrait::AtLeastNOperands<2u>::Impl, mlir::OpTrait::AttrSizedOperandSegments, mlir::OpTrait::OpInvariants, mlir::BytecodeOpInterface::Trait>::verifyInvariants(mlir::Operation*) + 120
10 mlir-opt                 0x0000000109c779c4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 2864
11 mlir-opt                 0x0000000109c77bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
12 mlir-opt                 0x0000000109c77bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
13 mlir-opt                 0x0000000109c76e80 mlir::verify(mlir::Operation*, bool) + 68
14 mlir-opt                 0x0000000109b8a518 mlir::parseAsmSourceFile(llvm::SourceMgr const&, mlir::Block*, mlir::ParserConfig const&, mlir::AsmParserState*, mlir::AsmParserCodeCompleteContext*) + 3116
15 mlir-opt                 0x0000000109b5eef0 mlir::parseSourceFile(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::Block*, mlir::ParserConfig const&, mlir::LocationAttr*) + 272
16 mlir-opt                 0x00000001051802e8 mlir::parseSourceFileForTool(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::ParserConfig const&, bool) + 100
17 mlir-opt                 0x000000010517f75c performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 400
18 mlir-opt                 0x000000010517f538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
19 mlir-opt                 0x0000000109c84d44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
20 mlir-opt                 0x0000000105178ae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
21 mlir-opt                 0x0000000105178fc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
22 mlir-opt                 0x0000000105179234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
23 mlir-opt                 0x0000000104e2d970 main + 160
24 dyld                     0x00000001893944e4 start + 6992"#,
        }
        reject_verify mma_sp_sync_cover_5 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 0, 2, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sp.sync' op Could not match types for the A operands; expected one of 2xvector<2xf16> but got "#,
        }
        reject_verify mma_sp_sync_cover_6 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 0, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sp.sync' op Could not match types for the B operands; expected one of 2xvector<2xf16> but got "#,
        }
        reject_verify mma_sp_sync_cover_7 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 0, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sp.sync' op ctype does not match dtype"#,
        }
    }
}
