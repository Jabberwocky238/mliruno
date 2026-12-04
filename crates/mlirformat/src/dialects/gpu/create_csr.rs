#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.create_csr`: Create sparse matrix in CSR format operation
///
/// The `gpu.create_csr` operation initializes a sparse matrix in CSR format
/// with the given sizes from the given position, index, and values buffers.
/// The buffers must already be copied from the host to the device prior to
/// using this operation. The operation returns a handle to the sparse
/// matrix descriptor.
///
/// The CSR format has exactly the same memory layout as its transpose
/// in CSC format (and vice versa).
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %spmat, %token = gpu.create_csr async [%dep] %rows, %cols, %nnz, %rowPos,
///     %colIdx, %values : memref<?xindex>, memref<?xindex>, memref<?xf64>
/// ```
#[mlir::op(
    "gpu.create_csr",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $rows `,` $cols `,` $nnz `,` $rowPos `,` $colIdxs `,` $values attr-dict `:` type($rowPos) `,` type($colIdxs) `,` type($values)",
    results(
        spmat,
        async_token
    ),
    types(
        "rows" = Tp::Index,
        "cols" = Tp::Index,
        "nnz" = Tp::Index,
        "rowPos" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "colIdxs" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "values" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct CreateCsrOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(rows_ty)]
    pub rows: ValueId,
    #[slot(cols_ty)]
    pub cols: ValueId,
    #[slot(nnz_ty)]
    pub nnz: ValueId,
    #[slot(row_pos_ty, name = "rowPos")]
    pub row_pos: ValueId,
    #[slot(col_idxs_ty, name = "colIdxs")]
    pub col_idxs: ValueId,
    #[slot(values_ty)]
    pub values: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = index)]
    pub rows_ty: Type<'a>,
    #[dtype(is = index)]
    pub cols_ty: Type<'a>,
    #[dtype(is = index)]
    pub nnz_ty: Type<'a>,
    pub row_pos_ty: Type<'a>,
    pub col_idxs_ty: Type<'a>,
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
        accept create_csr_doc {
            input: r#"func.func @f(%dep: !gpu.async.token, %rows: index, %cols: index, %nnz: index, %rowPos: memref<?xindex>, %colIdx: memref<?xindex>, %values: memref<?xf64>) {
  %spmat, %token = gpu.create_csr async [%dep] %rows, %cols, %nnz, %rowPos,
      %colIdx, %values : memref<?xindex>, memref<?xindex>, memref<?xf64>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xindex>, %arg6: memref<?xf64>) {
    %spmat, %asyncToken = gpu.create_csr async [%arg0] %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xindex>, %arg6: memref<?xf64>):
    %0:2 = "gpu.create_csr"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_csr_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xindex>, %arg6: memref<?xf64>):
    %0:2 = "gpu.create_csr"(%arg1, %arg2, %arg3, %arg4, %arg5, %arg6) : (index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xindex>, %arg6: memref<?xf64>) {
    %spmat, %asyncToken = gpu.create_csr async %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xindex>, %arg6: memref<?xf64>):
    %0:2 = "gpu.create_csr"(%arg1, %arg2, %arg3, %arg4, %arg5, %arg6) : (index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_csr_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xindex>, %arg6: memref<?xf64>):
    %0 = "gpu.create_csr"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xindex>, %arg6: memref<?xf64>) {
    %spmat = gpu.create_csr [%arg0] %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xindex>, %arg6: memref<?xf64>):
    %0 = "gpu.create_csr"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> !gpu.sparse.spmat_handle
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
