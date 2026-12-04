#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.memset`: GPU memset operation
///
/// The `gpu.memset` operation sets the content of memref to a scalar value.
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
/// %token = gpu.memset async [%dep] %dst, %value : memref<?xf32, 1>, f32
/// ```
#[mlir::op(
    "gpu.memset",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $dst`,` $value `:` type($dst)`,` type($value) attr-dict",
    results(async_token),
    effects(write(operand = 1)),
    types(
        "dst" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "value" = Tp::Not(&Tp::Token)
    ),
    matches("all of {dst, value} have same element type" = Same(
        What::Elem,
        &[
            "dst",
            "value"
        ]
    ))
)]
pub struct MemsetOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    pub dst_ty: Type<'a>,
    pub value_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept memset_accept_0 {
            input: r#"func.func @memset_after_cast(%arg0: memref<10xf32>, %arg1: f32) {
  %0 = memref.cast %arg0 : memref<10xf32> to memref<?xf32>
  gpu.memset %0, %arg1 : memref<?xf32>, f32
  return
}
"#,
            custom: r#"module {
  func.func @memset_after_cast(%arg0: memref<10xf32>, %arg1: f32) {
    %cast = memref.cast %arg0 : memref<10xf32> to memref<?xf32>
    gpu.memset  %cast, %arg1 : memref<?xf32>, f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, f32) -> (), sym_name = "memset_after_cast"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: f32):
    %0 = "memref.cast"(%arg0) : (memref<10xf32>) -> memref<?xf32>
    "gpu.memset"(%0, %arg1) : (memref<?xf32>, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memset_accept_1 {
            input: r#"module attributes {gpu.container_module} {

  func.func @foo(%dst : memref<7xf32, 1>, %value : f32) {
    %t0 = gpu.wait async
    %t1 = gpu.memset async [%t0] %dst, %value : memref<7xf32, 1>, f32
    gpu.wait [%t1]
    return
  }
}

module attributes {gpu.container_module} {

  func.func @foo16(%dst : memref<7xf16, 1>, %value : f16) {
    %t0 = gpu.wait async
    %t1 = gpu.memset async [%t0] %dst, %value : memref<7xf16, 1>, f16
    gpu.wait [%t1]
    return
  }
}
"#,
            custom: r#"module {
  module attributes {gpu.container_module} {
    func.func @foo(%arg0: memref<7xf32, 1>, %arg1: f32) {
      %0 = gpu.wait async
      %1 = gpu.memset async [%0] %arg0, %arg1 : memref<7xf32, 1>, f32
      gpu.wait [%1]
      return
    }
  }
  module attributes {gpu.container_module} {
    func.func @foo16(%arg0: memref<7xf16, 1>, %arg1: f16) {
      %0 = gpu.wait async
      %1 = gpu.memset async [%0] %arg0, %arg1 : memref<7xf16, 1>, f16
      gpu.wait [%1]
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "builtin.module"() ({
    "func.func"() <{function_type = (memref<7xf32, 1>, f32) -> (), sym_name = "foo"}> ({
    ^bb0(%arg2: memref<7xf32, 1>, %arg3: f32):
      %2 = "gpu.wait"() : () -> !gpu.async.token
      %3 = "gpu.memset"(%2, %arg2, %arg3) : (!gpu.async.token, memref<7xf32, 1>, f32) -> !gpu.async.token
      "gpu.wait"(%3) : (!gpu.async.token) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) {gpu.container_module} : () -> ()
  "builtin.module"() ({
    "func.func"() <{function_type = (memref<7xf16, 1>, f16) -> (), sym_name = "foo16"}> ({
    ^bb0(%arg0: memref<7xf16, 1>, %arg1: f16):
      %0 = "gpu.wait"() : () -> !gpu.async.token
      %1 = "gpu.memset"(%0, %arg0, %arg1) : (!gpu.async.token, memref<7xf16, 1>, f16) -> !gpu.async.token
      "gpu.wait"(%1) : (!gpu.async.token) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) {gpu.container_module} : () -> ()
}) : () -> ()

"#,
        }
    }
}
