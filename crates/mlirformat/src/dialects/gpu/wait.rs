#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.wait`: Wait for async gpu ops to complete.
///
/// This op synchronizes the host or the device with a list of dependent ops.
///
/// If the op contains the `async` keyword, it returns a new async token which
/// is synchronized with the op arguments. This new token is merely a shortcut
/// to the argument list, and one could replace the uses of the result with the
/// arguments for the same effect. The async version of this op is primarily
/// used to make each async token have a single use during lowering and
/// thereby make forks in async execution explicit. Example usage:
///
/// ```mlir
/// %t0 = gpu.foo async : !gpu.async.token
/// %t1 = gpu.bar async : !gpu.async.token
/// %t2 = gpu.wait async [%t0, %t1]
/// // gpu.baz doesn't run until gpu.foo and gpu.bar have both completed, just
/// // as if the async dependencies were [%t0, %t1].
/// %t3 = gpu.baz async [%t2]
/// ```
///
/// If the op does not contain the `async` keyword, it does not return a new
/// async token but blocks until all ops producing the async dependency tokens
/// finished execution. All dependent memory operations are visible to the host
/// once this op completes. Example usage:
///
/// ```mlir
/// %t0 = gpu.foo async : !gpu.async.token
/// %t1 = gpu.bar async : !gpu.async.token
/// // The gpu.wait op blocks until gpu.foo and gpu.bar have completed.
/// gpu.wait [%t0, %t1]
/// ```
#[mlir::op(
    "gpu.wait",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) attr-dict",
    results(async_token)
)]
pub struct WaitOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wait_accept_0 {
            input: r#"func.func @fold_wait_op_test1() {
  %1 = gpu.wait async
  gpu.wait []
  %3 = gpu.wait async
  gpu.wait [%3]
  return
}
"#,
            custom: r#"module {
  func.func @fold_wait_op_test1() {
    %0 = gpu.wait async
    gpu.wait 
    %1 = gpu.wait async
    gpu.wait [%1]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "fold_wait_op_test1"}> ({
    %0 = "gpu.wait"() : () -> !gpu.async.token
    "gpu.wait"() : () -> ()
    %1 = "gpu.wait"() : () -> !gpu.async.token
    "gpu.wait"(%1) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wait_accept_1 {
            input: r#"module attributes {gpu.container_module} {

  func.func @foo() {
    %t0 = gpu.wait async
    %t1 = gpu.wait async [%t0]
    gpu.wait [%t0, %t1]
    return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @foo() {
    %0 = gpu.wait async
    %1 = gpu.wait async [%0]
    gpu.wait [%0, %1]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "foo"}> ({
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1 = "gpu.wait"(%0) : (!gpu.async.token) -> !gpu.async.token
    "gpu.wait"(%0, %1) : (!gpu.async.token, !gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept wait_accept_2 {
            input: r#"module attributes {gpu.container_module} {

  func.func @dynamic(%dst : memref<?x?xf32, 1>, %src : memref<?x?xf32>) {
    %t0 = gpu.wait async
    %t1 = gpu.memcpy async [%t0] %dst, %src : memref<?x?xf32, 1>, memref<?x?xf32>
    return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @dynamic(%arg0: memref<?x?xf32, 1>, %arg1: memref<?x?xf32>) {
    %0 = gpu.wait async
    %1 = gpu.memcpy async [%0] %arg0, %arg1 : memref<?x?xf32, 1>, memref<?x?xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf32, 1>, memref<?x?xf32>) -> (), sym_name = "dynamic"}> ({
  ^bb0(%arg0: memref<?x?xf32, 1>, %arg1: memref<?x?xf32>):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1 = "gpu.memcpy"(%0, %arg0, %arg1) : (!gpu.async.token, memref<?x?xf32, 1>, memref<?x?xf32>) -> !gpu.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
    }
}
