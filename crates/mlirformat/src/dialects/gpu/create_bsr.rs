#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.create_bsr`: Create sparse matrix in BSR format operation
///
/// The `gpu.create_bsr` operation initializes a sparse matrix in BSR format
/// with the given sizes for the matrix and blocks from the given position,
/// index, and values buffers. The buffers must already be copied from the
/// host to the device prior to using this operation. The operation returns
/// a handle to the sparse matrix descriptor.
///
/// The BSR format is similar to CSR, where the column indices represent
/// two-dimensional blocks instead of a single matrix entry. Note that this
/// operation (currently) only supports storage with **square** blocks,
/// i.e., `rBlockSize == cBlockSize`.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %spmat, %token = gpu.create_bsr async [%dep]
///    %brows, %bcols, %bnnz, %rBlockSize, %cBlockSize,
///    %bRowPos, %bColIdxs, %values : memref<?xindex>, memref<?xindex>, memref<?xf64>
/// ```
#[mlir::op(
    "gpu.create_bsr",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $brows `,` $bcols `,` $bnnz `,` $rBlockSize `,` $cBlockSize `,` $bRowPos `,` $bColIdxs `,` $values attr-dict `:` type($bRowPos) `,` type($bColIdxs) `,` type($values)",
    results(
        spmat,
        async_token
    ),
    types(
        "brows" = Tp::Index,
        "bcols" = Tp::Index,
        "bnnz" = Tp::Index,
        "rBlockSize" = Tp::Index,
        "cBlockSize" = Tp::Index,
        "bRowPos" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "bColIdxs" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "values" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct CreateBsrOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(brows_ty)]
    pub brows: ValueId,
    #[slot(bcols_ty)]
    pub bcols: ValueId,
    #[slot(bnnz_ty)]
    pub bnnz: ValueId,
    #[slot(r_block_size_ty, name = "rBlockSize")]
    pub r_block_size: ValueId,
    #[slot(c_block_size_ty, name = "cBlockSize")]
    pub c_block_size: ValueId,
    #[slot(b_row_pos_ty, name = "bRowPos")]
    pub b_row_pos: ValueId,
    #[slot(b_col_idxs_ty, name = "bColIdxs")]
    pub b_col_idxs: ValueId,
    #[slot(values_ty)]
    pub values: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = index)]
    pub brows_ty: Type<'a>,
    #[dtype(is = index)]
    pub bcols_ty: Type<'a>,
    #[dtype(is = index)]
    pub bnnz_ty: Type<'a>,
    #[dtype(is = index)]
    pub r_block_size_ty: Type<'a>,
    #[dtype(is = index)]
    pub c_block_size_ty: Type<'a>,
    pub b_row_pos_ty: Type<'a>,
    pub b_col_idxs_ty: Type<'a>,
    pub values_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept create_bsr_doc {
            input: r#"func.func @f(%dep: !gpu.async.token, %brows: index, %bcols: index, %bnnz: index, %rBlockSize: index, %cBlockSize: index, %bRowPos: memref<?xindex>, %bColIdxs: memref<?xindex>, %values: memref<?xf64>) {
  %spmat, %token = gpu.create_bsr async [%dep]
     %brows, %bcols, %bnnz, %rBlockSize, %cBlockSize,
     %bRowPos, %bColIdxs, %values : memref<?xindex>, memref<?xindex>, memref<?xf64>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: memref<?xindex>, %arg7: memref<?xindex>, %arg8: memref<?xf64>) {
    %spmat, %asyncToken = gpu.create_bsr async [%arg0] %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: memref<?xindex>, %arg7: memref<?xindex>, %arg8: memref<?xf64>):
    %0:2 = "gpu.create_bsr"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8) : (!gpu.async.token, index, index, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_bsr_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: memref<?xindex>, %arg7: memref<?xindex>, %arg8: memref<?xf64>):
    %0:2 = "gpu.create_bsr"(%arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8) : (index, index, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: memref<?xindex>, %arg7: memref<?xindex>, %arg8: memref<?xf64>) {
    %spmat, %asyncToken = gpu.create_bsr async %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: memref<?xindex>, %arg7: memref<?xindex>, %arg8: memref<?xf64>):
    %0:2 = "gpu.create_bsr"(%arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8) : (index, index, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_bsr_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: memref<?xindex>, %arg7: memref<?xindex>, %arg8: memref<?xf64>):
    %0 = "gpu.create_bsr"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8) : (!gpu.async.token, index, index, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: memref<?xindex>, %arg7: memref<?xindex>, %arg8: memref<?xf64>) {
    %spmat = gpu.create_bsr [%arg0] %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: memref<?xindex>, %arg7: memref<?xindex>, %arg8: memref<?xf64>):
    %0 = "gpu.create_bsr"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8) : (!gpu.async.token, index, index, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> !gpu.sparse.spmat_handle
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
