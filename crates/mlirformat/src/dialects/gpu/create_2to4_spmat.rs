#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.create_2to4_spmat`: Create sparse matrix with 2:4 sparsity operation
///
/// The `gpu.create_2to4_spmat` operation initializes a sparse matrix in dense
/// format with 2:4 sparsity.
/// The buffers must already be copied from the host to the device prior to
/// using this operation. The operation returns a handle to the sparse
/// matrix descriptor.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %spmat, %token = gpu.create_2to4_spmat async [%dep] {PRUNE_AND_CHECK} %rows, %cols, %mem: memref<?xf64>
/// ```
#[mlir::op(
    "gpu.create_2to4_spmat",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) `{` $pruneFlag `}` $rows `,` $cols `,` $memref attr-dict `:` type($memref)",
    results(
        sp_mat,
        async_token
    ),
    ods("pruneFlag" = C::DialectCases(
        "gpu.prune_2to4_spmat_flag",
        Pick::OneOf(&[
            "NONE",
            "PRUNE_ONLY",
            "PRUNE_AND_CHECK"
        ])
    )),
    types(
        "rows" = Tp::Index,
        "cols" = Tp::Index,
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct Create2To4SpMatOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(rows_ty)]
    pub rows: ValueId,
    #[slot(cols_ty)]
    pub cols: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[attr(name = "pruneFlag", dialect = "gpu<prune_2to4_spmat_flag", default = "PRUNE_AND_CHECK")]
    pub prune_flag: Option<Attribute<'a>>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = index)]
    pub rows_ty: Type<'a>,
    #[dtype(is = index)]
    pub cols_ty: Type<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(name = "spMat", is = "!gpu.sparse.spmat_handle")]
    pub sp_mat: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept create_2to4_spmat_accept_0 {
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
        accept create_2to4_spmat_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "matmul"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1:2 = "gpu.alloc"(%0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %2:2 = "gpu.alloc"(%1#1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %3:2 = "gpu.create_2to4_spmat"(%arg0, %arg0, %1#0) <{pruneFlag = #gpu<prune_2to4_spmat_flag PRUNE_AND_CHECK>}> : (index, index, memref<?xf16>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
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
            custom: r#"module attributes {gpu.container_module} {
  func.func @matmul(%arg0: index) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] (%arg0) : memref<?xf16>
    %memref_0, %asyncToken_1 = gpu.alloc async [%asyncToken] (%arg0) : memref<?xf16>
    %spMat, %asyncToken_2 = gpu.create_2to4_spmat async{PRUNE_AND_CHECK} %arg0, %arg0, %memref : memref<?xf16>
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
    %3:2 = "gpu.create_2to4_spmat"(%arg0, %arg0, %1#0) <{pruneFlag = #gpu<prune_2to4_spmat_flag PRUNE_AND_CHECK>}> : (index, index, memref<?xf16>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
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
        accept create_2to4_spmat_variant2_hand_cover_0 {
            input: r#"func.func @f(%m: memref<?xf64>, %n: index, %s: !gpu.sparse.spmat_handle, %d: !gpu.sparse.dntensor_handle, %e: !gpu.sparse.dntensor_handle, %buf: memref<?xf64>) {
  %0 = gpu.create_2to4_spmat {PRUNE_AND_CHECK} %n, %n, %m : memref<?xf64>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: memref<?xf64>, %arg1: index, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.dntensor_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: memref<?xf64>) {
    %spMat = gpu.create_2to4_spmat {PRUNE_AND_CHECK} %arg1, %arg1, %arg0 : memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf64>, index, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: memref<?xf64>, %arg1: index, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.dntensor_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: memref<?xf64>):
    %0 = "gpu.create_2to4_spmat"(%arg1, %arg1, %arg0) <{pruneFlag = #gpu<prune_2to4_spmat_flag PRUNE_AND_CHECK>}> : (index, index, memref<?xf64>) -> !gpu.sparse.spmat_handle
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
