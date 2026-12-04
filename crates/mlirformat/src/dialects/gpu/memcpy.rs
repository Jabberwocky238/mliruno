#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.memcpy`: GPU memcpy operation
///
/// The `gpu.memcpy` operation copies the content of one memref to another.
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
/// %token = gpu.memcpy async [%dep] %dst, %src : memref<?xf32, 1>, memref<?xf32>
/// ```
#[mlir::op(
    "gpu.memcpy",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $dst`,` $src `:` type($dst)`,` type($src) attr-dict",
    results(async_token),
    effects(
        write(operand = 1),
        read(operand = 2)
    ),
    types(
        "dst" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "src" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct MemcpyOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(src_ty)]
    pub src: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    pub dst_ty: Type<'a>,
    pub src_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept memcpy_accept_0 {
            input: r#"func.func @do_not_fold_memcpy_op3(%arg0: memref<1xi8>, %arg1: memref<i1>) {
  %0 = arith.constant 0 : index
  %1 = memref.view %arg0[%0][] : memref<1xi8> to memref<i1>
  gpu.memcpy  %1, %arg1 : memref<i1>, memref<i1>
  func.return
}
"#,
            custom: r#"module {
  func.func @do_not_fold_memcpy_op3(%arg0: memref<1xi8>, %arg1: memref<i1>) {
    %c0 = arith.constant 0 : index
    %view = memref.view %arg0[%c0][] : memref<1xi8> to memref<i1>
    gpu.memcpy  %view, %arg1 : memref<i1>, memref<i1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi8>, memref<i1>) -> (), sym_name = "do_not_fold_memcpy_op3"}> ({
  ^bb0(%arg0: memref<1xi8>, %arg1: memref<i1>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.view"(%arg0, %0) : (memref<1xi8>, index) -> memref<i1>
    "gpu.memcpy"(%1, %arg1) : (memref<i1>, memref<i1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memcpy_accept_1 {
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
        accept memcpy_accept_2 {
            input: r#"module attributes {gpu.container_module} {

  func.func @foo(%dst : memref<7xf32, 1>, %src : memref<7xf32>) {
    %t0 = gpu.wait async
    %t1 = gpu.memcpy async [%t0] %dst, %src : memref<7xf32, 1>, memref<7xf32>
    gpu.wait [%t1]
    return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @foo(%arg0: memref<7xf32, 1>, %arg1: memref<7xf32>) {
    %0 = gpu.wait async
    %1 = gpu.memcpy async [%0] %arg0, %arg1 : memref<7xf32, 1>, memref<7xf32>
    gpu.wait [%1]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<7xf32, 1>, memref<7xf32>) -> (), sym_name = "foo"}> ({
  ^bb0(%arg0: memref<7xf32, 1>, %arg1: memref<7xf32>):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1 = "gpu.memcpy"(%0, %arg0, %arg1) : (!gpu.async.token, memref<7xf32, 1>, memref<7xf32>) -> !gpu.async.token
    "gpu.wait"(%1) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
    }
}
