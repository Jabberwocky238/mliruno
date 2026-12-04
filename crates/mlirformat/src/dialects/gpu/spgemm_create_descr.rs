#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.spgemm_create_descr`: SpGEMM Create Descr operation
///
/// The `gpu.spgemm_create_descr` creates a descriptor for the SpGEMM operation.
/// The descriptor describes the SpGEMM operation and stores the internal data
/// throughout the computation. It needs to be passed as an argument to
/// spgemm_* operations.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a `!gpu.async.token` in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %desc, %token = gpu.spgemm_create_descr async [%dep]
/// ```
#[mlir::op(
    "gpu.spgemm_create_descr",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) attr-dict",
    results(
        desc,
        async_token
    )
)]
pub struct SpGEMMCreateDescrOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spgemmop_handle")]
    pub desc: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept spgemm_create_descr_doc {
            input: r#"func.func @f(%dep: !gpu.async.token) {
  %desc, %token = gpu.spgemm_create_descr async [%dep]
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token) {
    %desc, %asyncToken = gpu.spgemm_create_descr async [%arg0]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token):
    %0:2 = "gpu.spgemm_create_descr"(%arg0) : (!gpu.async.token) -> (!gpu.sparse.spgemmop_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spgemm_create_descr_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token):
    %0:2 = "gpu.spgemm_create_descr"() : () -> (!gpu.sparse.spgemmop_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token) {
    %desc, %asyncToken = gpu.spgemm_create_descr async
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token):
    %0:2 = "gpu.spgemm_create_descr"() : () -> (!gpu.sparse.spgemmop_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spgemm_create_descr_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token):
    %0 = "gpu.spgemm_create_descr"(%arg0) : (!gpu.async.token) -> (!gpu.sparse.spgemmop_handle)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token) {
    %desc = gpu.spgemm_create_descr [%arg0]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token):
    %0 = "gpu.spgemm_create_descr"(%arg0) : (!gpu.async.token) -> !gpu.sparse.spgemmop_handle
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
