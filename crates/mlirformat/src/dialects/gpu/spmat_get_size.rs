#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.spmat_get_size`: SpMat get size operation
///
/// The `gpu.spmat_get_size` operation retrieves the number of rows, number of
/// columns, and number of non-zero elements of a sparse matrix.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a `!gpu.async.token` in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %rows, %cols, %nnz, %token = gpu.spmat_get_size async [%dep] %spmatC
/// ```
#[mlir::op(
    "gpu.spmat_get_size",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $spmat attr-dict",
    results(
        rows,
        cols,
        nnz,
        async_token
    ),
    types(
        "rows" = Tp::Index,
        "cols" = Tp::Index,
        "nnz" = Tp::Index
    )
)]
pub struct SpMatGetSizeOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_ty)]
    pub spmat: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_ty: Type<'a>,
    #[dtype(is = index)]
    pub rows: Type<'a>,
    #[dtype(is = index)]
    pub cols: Type<'a>,
    #[dtype(is = index)]
    pub nnz: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept spmat_get_size_doc {
            input: r#"func.func @f(%dep: !gpu.async.token, %spmatC: !gpu.sparse.spmat_handle) {
  %rows, %cols, %nnz, %token = gpu.spmat_get_size async [%dep] %spmatC
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle) {
    %rows, %cols, %nnz, %asyncToken = gpu.spmat_get_size async [%arg0] %arg1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle):
    %0:4 = "gpu.spmat_get_size"(%arg0, %arg1) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> (index, index, index, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spmat_get_size_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle):
    %0:4 = "gpu.spmat_get_size"(%arg1) : (!gpu.sparse.spmat_handle) -> (index, index, index, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle) {
    %rows, %cols, %nnz, %asyncToken = gpu.spmat_get_size async %arg1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle):
    %0:4 = "gpu.spmat_get_size"(%arg1) : (!gpu.sparse.spmat_handle) -> (index, index, index, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spmat_get_size_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle):
    %0:3 = "gpu.spmat_get_size"(%arg0, %arg1) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> (index, index, index)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle) {
    %rows, %cols, %nnz = gpu.spmat_get_size [%arg0] %arg1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle):
    %0:3 = "gpu.spmat_get_size"(%arg0, %arg1) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> (index, index, index)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
