#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.create_coo_aos`: Create sparse matrix in COO format operation (AoS)
///
/// The `gpu.create_coo_aos` operation initializes a sparse matrix in COO format
/// with the given sizes from the given index and values buffers. The buffers
/// must already be copied from the host to the device prior to using this
/// operation. The operation returns a handle to the sparse matrix descriptor.
/// Unlike the default `gpu.create_coo` operation, this operation builds the
/// COO format from a single index buffer in AoS format (note that this
/// feature has been deprecated in cuSparse 11.2).
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %spmat, %token = gpu.create_coo_aos async [%dep] %rows, %cols, %nnz, %idxs,
///     %values : memref<?xindex>, memref<?xf64>
/// ```
#[mlir::op(
    "gpu.create_coo_aos",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $rows `,` $cols `,` $nnz `,` $idxs `,` $values attr-dict `:` type($idxs) `,` type($values)",
    results(
        spmat,
        async_token
    ),
    types(
        "rows" = Tp::Index,
        "cols" = Tp::Index,
        "nnz" = Tp::Index,
        "idxs" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "values" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct CreateCooAoSOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(rows_ty)]
    pub rows: ValueId,
    #[slot(cols_ty)]
    pub cols: ValueId,
    #[slot(nnz_ty)]
    pub nnz: ValueId,
    #[slot(idxs_ty)]
    pub idxs: ValueId,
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
    pub idxs_ty: Type<'a>,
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
        accept create_coo_aos_doc {
            input: r#"func.func @f(%dep: !gpu.async.token, %rows: index, %cols: index, %nnz: index, %idxs: memref<?xindex>, %values: memref<?xf64>) {
  %spmat, %token = gpu.create_coo_aos async [%dep] %rows, %cols, %nnz, %idxs,
      %values : memref<?xindex>, memref<?xf64>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xf64>) {
    %spmat, %asyncToken = gpu.create_coo_aos async [%arg0] %arg1, %arg2, %arg3, %arg4, %arg5 : memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xf64>):
    %0:2 = "gpu.create_coo_aos"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_coo_aos_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xf64>):
    %0:2 = "gpu.create_coo_aos"(%arg1, %arg2, %arg3, %arg4, %arg5) : (index, index, index, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xf64>) {
    %spmat, %asyncToken = gpu.create_coo_aos async %arg1, %arg2, %arg3, %arg4, %arg5 : memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xf64>):
    %0:2 = "gpu.create_coo_aos"(%arg1, %arg2, %arg3, %arg4, %arg5) : (index, index, index, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_coo_aos_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xf64>):
    %0 = "gpu.create_coo_aos"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xf64>) {
    %spmat = gpu.create_coo_aos [%arg0] %arg1, %arg2, %arg3, %arg4, %arg5 : memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xf64>):
    %0 = "gpu.create_coo_aos"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xf64>) -> !gpu.sparse.spmat_handle
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
