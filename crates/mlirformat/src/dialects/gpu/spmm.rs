#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.spmm`: SpMM operation
///
/// The `gpu.spmm` operation performs the SpMM operation on the given sparse and
/// dense matrix, and buffer.  The operation expects handles returned by previous
/// sparse operations to construct an environment and the operands for SpMM. The
/// buffer must have been allocated on the device.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// The matrix arguments can also be associated with one of the following
/// operators: NON_TRANSPOSE, TRANSPOSE, CONJUGATE_TRANSPOSE. The default value
/// is NON_TRANSPOSE.
///
/// Example:
///
/// ```mlir
/// %token = gpu.spmm async [%dep] %spmatA{TRANSPOSE}, %dnmatB{TRANSPOSE}, %dnmatC, %buffers : type($buffers) into f32
/// ```
#[mlir::op(
    "gpu.spmm",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $spmatA (`{` $modeA^ `}`)? `,` $dnmatB (`{` $modeB^ `}`)? `,` $dnmatC `,` $buffers attr-dict `:` type($buffers) `into` $computeType",
    results(async_token),
    traits(AttrSizedOperandSegments),
    ods(
        "modeA" = C::DialectCases(
            "gpu.mat_transpose_mode",
            Pick::OneOf(&[
                "NON_TRANSPOSE",
                "TRANSPOSE",
                "CONJUGATE_TRANSPOSE"
            ])
        ),
        "modeB" = C::DialectCases(
            "gpu.mat_transpose_mode",
            Pick::OneOf(&[
                "NON_TRANSPOSE",
                "TRANSPOSE",
                "CONJUGATE_TRANSPOSE"
            ])
        ),
        "computeType" = C::Type(None)
    ),
    types("buffers" = Tp::And(&[
        Tp::MemRef,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct SpMMOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_a_ty, name = "spmatA")]
    pub spmat_a: ValueId,
    #[slot(dnmat_b_ty, name = "dnmatB")]
    pub dnmat_b: ValueId,
    #[slot(dnmat_c_ty, name = "dnmatC")]
    pub dnmat_c: ValueId,
    #[slot(buffers_ty)]
    pub buffers: Vec<ValueId>,
    #[attr(name = "modeA", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'a>>,
    #[attr(name = "modeB", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'a>>,
    #[attr(name = "computeType")]
    pub compute_type: Attribute<'a>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_a_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_b_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_c_ty: Type<'a>,
    pub buffers_ty: Vec<Type<'a>>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept spmm_accept_0 {
            input: r#"module attributes {gpu.container_module} {

  func.func @matmul(%arg0: index) {
    %token0 = gpu.wait async
    %mem1, %token1 = gpu.alloc async [%token0] (%arg0) : memref<?xf16>
    %mem2, %token2 = gpu.alloc async [%token1] (%arg0) : memref<?xf16>
    %spmat, %token4 = gpu.create_2to4_spmat async [%token2] {PRUNE_AND_CHECK} %arg0, %arg0, %mem1:  memref<?xf16>
    %dnmat, %token5 = gpu.create_dn_tensor async [%token4]  %mem2, %arg0, %arg0 : index, index into memref<?xf16>
    %bufferSz0, %bufferSz1, %bufferSz2, %token6 = gpu.spmm_buffer_size async [%token5] %spmat, %dnmat, %dnmat : index,index,index into f16
    %token7 = gpu.spmm async [%token6] %spmat, %dnmat, %dnmat, %mem2, %mem2, %mem2 : memref<?xf16>,memref<?xf16>,memref<?xf16> into f16
    %token8 = gpu.destroy_sp_mat async [%token7] %spmat
    %token9 = gpu.destroy_dn_tensor async [%token8] %dnmat
    gpu.wait [%token9]
    return
  }

}
"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @matmul(%arg0: index) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] (%arg0) : memref<?xf16>
    %memref_0, %asyncToken_1 = gpu.alloc async [%asyncToken] (%arg0) : memref<?xf16>
    %spMat, %asyncToken_2 = gpu.create_2to4_spmat async [%asyncToken_1]{PRUNE_AND_CHECK} %arg0, %arg0, %memref : memref<?xf16>
    %dnTensor, %asyncToken_3 = gpu.create_dn_tensor async [%asyncToken_2] %memref_0, %arg0, %arg0 : index, index into memref<?xf16>
    %bufferSzs:3, %asyncToken_4 = gpu.spmm_buffer_size async [%asyncToken_3] %spMat, %dnTensor, %dnTensor : index, index, index into f16
    %1 = gpu.spmm async [%asyncToken_4] %spMat, %dnTensor, %dnTensor, %memref_0, %memref_0, %memref_0 : memref<?xf16>, memref<?xf16>, memref<?xf16> into f16
    %2 = gpu.destroy_sp_mat async [%1] %spMat
    %3 = gpu.destroy_dn_tensor async [%2] %dnTensor
    gpu.wait [%3]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "matmul"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1:2 = "gpu.alloc"(%0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %2:2 = "gpu.alloc"(%1#1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %3:2 = "gpu.create_2to4_spmat"(%2#1, %arg0, %arg0, %1#0) <{pruneFlag = #gpu<prune_2to4_spmat_flag PRUNE_AND_CHECK>}> : (!gpu.async.token, index, index, memref<?xf16>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %4:2 = "gpu.create_dn_tensor"(%3#1, %2#0, %arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 2>}> : (!gpu.async.token, memref<?xf16>, index, index) -> (!gpu.sparse.dntensor_handle, !gpu.async.token)
    %5:4 = "gpu.spmm_buffer_size"(%4#1, %3#0, %4#0, %4#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, resultSegmentSizes = array<i32: 3, 1>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle) -> (index, index, index, !gpu.async.token)
    %6 = "gpu.spmm"(%5#3, %3#0, %4#0, %4#0, %2#0, %2#0, %2#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 3>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf16>, memref<?xf16>, memref<?xf16>) -> !gpu.async.token
    %7 = "gpu.destroy_sp_mat"(%6, %3#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %8 = "gpu.destroy_dn_tensor"(%7, %4#0) : (!gpu.async.token, !gpu.sparse.dntensor_handle) -> !gpu.async.token
    "gpu.wait"(%8) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept spmm_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "matmul"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1:2 = "gpu.alloc"(%0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %2:2 = "gpu.alloc"(%1#1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %3:2 = "gpu.create_2to4_spmat"(%2#1, %arg0, %arg0, %1#0) <{pruneFlag = #gpu<prune_2to4_spmat_flag PRUNE_AND_CHECK>}> : (!gpu.async.token, index, index, memref<?xf16>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %4:2 = "gpu.create_dn_tensor"(%3#1, %2#0, %arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 2>}> : (!gpu.async.token, memref<?xf16>, index, index) -> (!gpu.sparse.dntensor_handle, !gpu.async.token)
    %5:4 = "gpu.spmm_buffer_size"(%4#1, %3#0, %4#0, %4#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, resultSegmentSizes = array<i32: 3, 1>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle) -> (index, index, index, !gpu.async.token)
    %6 = "gpu.spmm"(%3#0, %4#0, %4#0, %2#0, %2#0, %2#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, operandSegmentSizes = array<i32: 0, 1, 1, 1, 3>}> : (!gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf16>, memref<?xf16>, memref<?xf16>) -> !gpu.async.token
    %7 = "gpu.destroy_sp_mat"(%6, %3#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %8 = "gpu.destroy_dn_tensor"(%7, %4#0) : (!gpu.async.token, !gpu.sparse.dntensor_handle) -> !gpu.async.token
    "gpu.wait"(%8) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @matmul(%arg0: index) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] (%arg0) : memref<?xf16>
    %memref_0, %asyncToken_1 = gpu.alloc async [%asyncToken] (%arg0) : memref<?xf16>
    %spMat, %asyncToken_2 = gpu.create_2to4_spmat async [%asyncToken_1]{PRUNE_AND_CHECK} %arg0, %arg0, %memref : memref<?xf16>
    %dnTensor, %asyncToken_3 = gpu.create_dn_tensor async [%asyncToken_2] %memref_0, %arg0, %arg0 : index, index into memref<?xf16>
    %bufferSzs:3, %asyncToken_4 = gpu.spmm_buffer_size async [%asyncToken_3] %spMat, %dnTensor, %dnTensor : index, index, index into f16
    %1 = gpu.spmm async %spMat, %dnTensor, %dnTensor, %memref_0, %memref_0, %memref_0 : memref<?xf16>, memref<?xf16>, memref<?xf16> into f16
    %2 = gpu.destroy_sp_mat async [%1] %spMat
    %3 = gpu.destroy_dn_tensor async [%2] %dnTensor
    gpu.wait [%3]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "matmul"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1:2 = "gpu.alloc"(%0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %2:2 = "gpu.alloc"(%1#1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %3:2 = "gpu.create_2to4_spmat"(%2#1, %arg0, %arg0, %1#0) <{pruneFlag = #gpu<prune_2to4_spmat_flag PRUNE_AND_CHECK>}> : (!gpu.async.token, index, index, memref<?xf16>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %4:2 = "gpu.create_dn_tensor"(%3#1, %2#0, %arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 2>}> : (!gpu.async.token, memref<?xf16>, index, index) -> (!gpu.sparse.dntensor_handle, !gpu.async.token)
    %5:4 = "gpu.spmm_buffer_size"(%4#1, %3#0, %4#0, %4#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, resultSegmentSizes = array<i32: 3, 1>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle) -> (index, index, index, !gpu.async.token)
    %6 = "gpu.spmm"(%3#0, %4#0, %4#0, %2#0, %2#0, %2#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, operandSegmentSizes = array<i32: 0, 1, 1, 1, 3>}> : (!gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf16>, memref<?xf16>, memref<?xf16>) -> !gpu.async.token
    %7 = "gpu.destroy_sp_mat"(%6, %3#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %8 = "gpu.destroy_dn_tensor"(%7, %4#0) : (!gpu.async.token, !gpu.sparse.dntensor_handle) -> !gpu.async.token
    "gpu.wait"(%8) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept spmm_variant2_hand_cover_0 {
            input: r#"func.func @f(%m: memref<?xf64>, %n: index, %s: !gpu.sparse.spmat_handle, %d: !gpu.sparse.dntensor_handle, %e: !gpu.sparse.dntensor_handle, %buf: memref<?xf64>) {
  gpu.spmm %s, %d, %e, %buf : memref<?xf64> into f64
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: memref<?xf64>, %arg1: index, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.dntensor_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: memref<?xf64>) {
    gpu.spmm  %arg2, %arg3, %arg4, %arg5 : memref<?xf64> into f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf64>, index, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: memref<?xf64>, %arg1: index, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.dntensor_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: memref<?xf64>):
    "gpu.spmm"(%arg2, %arg3, %arg4, %arg5) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1>}> : (!gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spmm_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "matmul"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1:2 = "gpu.alloc"(%0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %2:2 = "gpu.alloc"(%1#1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %3:2 = "gpu.create_2to4_spmat"(%2#1, %arg0, %arg0, %1#0) <{pruneFlag = #gpu<prune_2to4_spmat_flag PRUNE_AND_CHECK>}> : (!gpu.async.token, index, index, memref<?xf16>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %4:2 = "gpu.create_dn_tensor"(%3#1, %2#0, %arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 2>}> : (!gpu.async.token, memref<?xf16>, index, index) -> (!gpu.sparse.dntensor_handle, !gpu.async.token)
    %5:4 = "gpu.spmm_buffer_size"(%4#1, %3#0, %4#0, %4#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, resultSegmentSizes = array<i32: 3, 1>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle) -> (index, index, index, !gpu.async.token)
    %6 = "gpu.spmm"(%5#3, %3#0, %4#0, %4#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle) -> !gpu.async.token
    %7 = "gpu.destroy_sp_mat"(%6, %3#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %8 = "gpu.destroy_dn_tensor"(%7, %4#0) : (!gpu.async.token, !gpu.sparse.dntensor_handle) -> !gpu.async.token
    "gpu.wait"(%8) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @matmul(%arg0: index) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] (%arg0) : memref<?xf16>
    %memref_0, %asyncToken_1 = gpu.alloc async [%asyncToken] (%arg0) : memref<?xf16>
    %spMat, %asyncToken_2 = gpu.create_2to4_spmat async [%asyncToken_1]{PRUNE_AND_CHECK} %arg0, %arg0, %memref : memref<?xf16>
    %dnTensor, %asyncToken_3 = gpu.create_dn_tensor async [%asyncToken_2] %memref_0, %arg0, %arg0 : index, index into memref<?xf16>
    %bufferSzs:3, %asyncToken_4 = gpu.spmm_buffer_size async [%asyncToken_3] %spMat, %dnTensor, %dnTensor : index, index, index into f16
    %1 = gpu.spmm async [%asyncToken_4] %spMat, %dnTensor, %dnTensor,  :  into f16
    %2 = gpu.destroy_sp_mat async [%1] %spMat
    %3 = gpu.destroy_dn_tensor async [%2] %dnTensor
    gpu.wait [%3]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "matmul"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1:2 = "gpu.alloc"(%0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %2:2 = "gpu.alloc"(%1#1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %3:2 = "gpu.create_2to4_spmat"(%2#1, %arg0, %arg0, %1#0) <{pruneFlag = #gpu<prune_2to4_spmat_flag PRUNE_AND_CHECK>}> : (!gpu.async.token, index, index, memref<?xf16>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %4:2 = "gpu.create_dn_tensor"(%3#1, %2#0, %arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 2>}> : (!gpu.async.token, memref<?xf16>, index, index) -> (!gpu.sparse.dntensor_handle, !gpu.async.token)
    %5:4 = "gpu.spmm_buffer_size"(%4#1, %3#0, %4#0, %4#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, resultSegmentSizes = array<i32: 3, 1>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle) -> (index, index, index, !gpu.async.token)
    %6 = "gpu.spmm"(%5#3, %3#0, %4#0, %4#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle) -> !gpu.async.token
    %7 = "gpu.destroy_sp_mat"(%6, %3#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %8 = "gpu.destroy_dn_tensor"(%7, %4#0) : (!gpu.async.token, !gpu.sparse.dntensor_handle) -> !gpu.async.token
    "gpu.wait"(%8) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
    }
}
