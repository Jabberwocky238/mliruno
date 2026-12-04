#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.dealloc`: GPU memory deallocation operation
///
/// The `gpu.dealloc` operation frees the region of memory referenced by a
/// memref which was originally created by the `gpu.alloc` operation. It is
/// similar to the `memref.dealloc` op, but supports asynchronous GPU execution.
///
/// The op does not execute before all async dependencies have finished
/// executing.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token.
///
/// Example:
///
/// ```mlir
/// %token = gpu.dealloc async [%dep] %memref : memref<8x64xf32, 1>
/// ```
#[mlir::op(
    "gpu.dealloc",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $memref attr-dict `:` type($memref)",
    results(async_token),
    effects(free(operand = 1)),
    types("memref" = Tp::And(&[
        Tp::MemRef,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct DeallocOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dealloc_accept_0 {
            input: r#"module attributes {gpu.container_module} {
  func.func @multi_dep_unsupported(%size : index) {
    %t1 = gpu.wait async
    %t2 = gpu.wait async
    %buf, %t3 = gpu.alloc async [%t1, %t2] (%size) : memref<?xf32>
    %t4 = gpu.dealloc async [%t3, %t1] %buf : memref<?xf32>
    gpu.wait [%t4]
    return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @multi_dep_unsupported(%arg0: index) {
    %0 = gpu.wait async
    %1 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0, %1] (%arg0) : memref<?xf32>
    %2 = gpu.dealloc async [%asyncToken, %0] %memref : memref<?xf32>
    gpu.wait [%2]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "multi_dep_unsupported"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1 = "gpu.wait"() : () -> !gpu.async.token
    %2:2 = "gpu.alloc"(%0, %1, %arg0) <{operandSegmentSizes = array<i32: 2, 1, 0>}> : (!gpu.async.token, !gpu.async.token, index) -> (memref<?xf32>, !gpu.async.token)
    %3 = "gpu.dealloc"(%2#1, %0, %2#0) : (!gpu.async.token, !gpu.async.token, memref<?xf32>) -> !gpu.async.token
    "gpu.wait"(%3) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept dealloc_accept_1 {
            input: r#"module attributes {gpu.container_module} {
  func.func @main(%size : index) {
    %0 = gpu.wait async
    %1, %2 = gpu.alloc async [%0] (%size) : memref<?xf32>
    %3 = gpu.dealloc async [%2] %1 : memref<?xf32>
    gpu.wait [%3]
    return
  }

  func.func @alloc_dealloc_sync(%size : index) {
    %0 = gpu.alloc (%size) : memref<?xf32>
    gpu.dealloc %0 : memref<?xf32>
    return
  }

  func.func @alloc_sync(%size : index) {
    %0 = gpu.alloc host_shared (%size) : memref<?xf32>
    %1 = gpu.wait async
    %2 = gpu.dealloc async [%1] %0 : memref<?xf32>
    gpu.wait [%2]
    return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @main(%arg0: index) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] (%arg0) : memref<?xf32>
    %1 = gpu.dealloc async [%asyncToken] %memref : memref<?xf32>
    gpu.wait [%1]
    return
  }
  func.func @alloc_dealloc_sync(%arg0: index) {
    %memref = gpu.alloc  (%arg0) : memref<?xf32>
    gpu.dealloc  %memref : memref<?xf32>
    return
  }
  func.func @alloc_sync(%arg0: index) {
    %memref = gpu.alloc  host_shared (%arg0) : memref<?xf32>
    %0 = gpu.wait async
    %1 = gpu.dealloc async [%0] %memref : memref<?xf32>
    gpu.wait [%1]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "main"}> ({
  ^bb0(%arg2: index):
    %4 = "gpu.wait"() : () -> !gpu.async.token
    %5:2 = "gpu.alloc"(%4, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf32>, !gpu.async.token)
    %6 = "gpu.dealloc"(%5#1, %5#0) : (!gpu.async.token, memref<?xf32>) -> !gpu.async.token
    "gpu.wait"(%6) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "alloc_dealloc_sync"}> ({
  ^bb0(%arg1: index):
    %3 = "gpu.alloc"(%arg1) <{operandSegmentSizes = array<i32: 0, 1, 0>}> : (index) -> memref<?xf32>
    "gpu.dealloc"(%3) : (memref<?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "alloc_sync"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.alloc"(%arg0) <{hostShared, operandSegmentSizes = array<i32: 0, 1, 0>}> : (index) -> memref<?xf32>
    %1 = "gpu.wait"() : () -> !gpu.async.token
    %2 = "gpu.dealloc"(%1, %0) : (!gpu.async.token, memref<?xf32>) -> !gpu.async.token
    "gpu.wait"(%2) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
    }
}
