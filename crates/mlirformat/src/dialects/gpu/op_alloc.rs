#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.alloc`: GPU memory allocation operation.
///
/// The `gpu.alloc` operation allocates a region of memory on the GPU. It is
/// similar to the `memref.alloc` op, but supports asynchronous GPU execution.
///
/// The op does not execute before all async dependencies have finished
/// executing.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it also returns a !gpu.async.token.
///
/// If the `host_shared` keyword is present, the memory will be allocated in a
/// memory accessible both on host and on device.
///
/// Example:
///
/// ```mlir
/// %memref, %token = gpu.alloc async [%dep] host_shared (%width) : memref<64x?xf32, 1>
/// ```
#[mlir::op(
    "gpu.alloc",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) (` ` `host_shared` $hostShared^)? ` ` `(` $dynamicSizes `)` (`` `[` $symbolOperands^ `]`)? attr-dict `:` type($memref)",
    results(
        memref,
        async_token
    ),
    traits(AttrSizedOperandSegments),
    effects(alloc(result = 0)),
    ods("hostShared" = C::Unit),
    types(
        "dynamicSizes" = Tp::Index,
        "symbolOperands" = Tp::Index
    ),
    verifier
)]
pub struct AllocOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[slot(symbol_operands_ty, name = "symbolOperands")]
    pub symbol_operands: Vec<ValueId>,
    #[attr(name = "hostShared")]
    pub host_shared: bool,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    #[dtype(is = index)]
    pub symbol_operands_ty: Type<'a>,
    pub memref: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for AllocOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            // a memref of no layout has no symbol
            if let (Some(sizes), Some(crate::Type::Shaped(s))) = (Some((0..v.ssa().spec(op).operands.len()).map(|k| v.ssa().operand_group(op, k).len()).collect::<alloc::vec::Vec<usize>>()), __outputs.first())
                && s.extras.is_empty()
                && sizes.get(2).is_some_and(|n| *n != 0)
            {
                return Err("symbol operand count does not equal memref symbol count".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept alloc_accept_0 {
            input: r#"func.func @gpu_dim_of_alloc(%size: index) -> index {
  %0 = gpu.alloc(%size) : memref<?xindex>
  %c0 = arith.constant 0 : index
  %1 = memref.dim %0, %c0 : memref<?xindex>
  return %1 : index
}
"#,
            custom: r#"module {
  func.func @gpu_dim_of_alloc(%arg0: index) -> index {
    %memref = gpu.alloc  (%arg0) : memref<?xindex>
    %c0 = arith.constant 0 : index
    %dim = memref.dim %memref, %c0 : memref<?xindex>
    return %dim : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "gpu_dim_of_alloc"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.alloc"(%arg0) <{operandSegmentSizes = array<i32: 0, 1, 0>}> : (index) -> memref<?xindex>
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "memref.dim"(%0, %1) : (memref<?xindex>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloc_accept_1 {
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
        accept alloc_accept_2 {
            input: r#"func.func @fold_wait_op_test2(%arg0: i1) -> (memref<5xf16>, memref<5xf16>) {
  %0 = gpu.wait async
  %memref, %asyncToken = gpu.alloc async [%0] () : memref<5xf16>
  gpu.wait [%0]
  %1 = gpu.wait async [%0]
  %memref_0, %asyncToken_0 = gpu.alloc async [%1] () : memref<5xf16>
  gpu.wait [%1]
  return %memref, %memref_0 : memref<5xf16>, memref<5xf16>
}
"#,
            custom: r#"module {
  func.func @fold_wait_op_test2(%arg0: i1) -> (memref<5xf16>, memref<5xf16>) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] () : memref<5xf16>
    gpu.wait [%0]
    %1 = gpu.wait async [%0]
    %memref_0, %asyncToken_1 = gpu.alloc async [%1] () : memref<5xf16>
    gpu.wait [%1]
    return %memref, %memref_0 : memref<5xf16>, memref<5xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (memref<5xf16>, memref<5xf16>), sym_name = "fold_wait_op_test2"}> ({
  ^bb0(%arg0: i1):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1:2 = "gpu.alloc"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<5xf16>, !gpu.async.token)
    "gpu.wait"(%0) : (!gpu.async.token) -> ()
    %2 = "gpu.wait"(%0) : (!gpu.async.token) -> !gpu.async.token
    %3:2 = "gpu.alloc"(%2) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<5xf16>, !gpu.async.token)
    "gpu.wait"(%2) : (!gpu.async.token) -> ()
    "func.return"(%1#0, %3#0) : (memref<5xf16>, memref<5xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloc_cover_0 {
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
        reject_verify alloc_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "gpu_dim_of_alloc"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.alloc"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 0, 1, 1>}> : (index, index) -> memref<?xindex>
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "memref.dim"(%0, %1) : (memref<?xindex>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'gpu.alloc' op symbol operand count does not equal memref symbol count"#,
        }
    }
}
