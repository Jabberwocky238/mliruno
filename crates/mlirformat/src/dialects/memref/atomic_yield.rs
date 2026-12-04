#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.atomic_yield`: yield operation for GenericAtomicRMWOp
///
/// "memref.atomic_yield" yields an SSA value from a
/// GenericAtomicRMWOp region.
#[mlir::op(
    "memref.atomic_yield",
    format = "$result attr-dict `:` type($result)",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [crate::dialects::memref::GenericAtomicRMWOp],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("result" = Tp::Not(&Tp::Token))
)]
pub struct AtomicYieldOp<'a> {
    #[slot(result_ty)]
    pub result: ValueId,
    pub result_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomic_yield_accept_0 {
            input: r#"func.func @test_atomic_yield(%I: memref<10xf32>, %idx : index) {
  %x = memref.generic_atomic_rmw %I[%idx] : memref<10xf32> {
  ^bb0(%current_value : f32):
    %c1 = arith.constant 1.0 : f32
    memref.atomic_yield %c1 : f32
  }
  func.return
}
"#,
            custom: r#"module {
  func.func @test_atomic_yield(%arg0: memref<10xf32>, %arg1: index) {
    %0 = memref.generic_atomic_rmw %arg0[%arg1] : memref<10xf32> {
    ^bb0(%arg2: f32):
      %cst = arith.constant 1.000000e+00 : f32
      memref.atomic_yield %cst : f32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test_atomic_yield"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "memref.generic_atomic_rmw"(%arg0, %arg1) ({
    ^bb0(%arg2: f32):
      %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "memref.atomic_yield"(%1) : (f32) -> ()
    }) : (memref<10xf32>, index) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_yield_accept_1 {
            input: r#"llvm.func @generic_atomic_rmw_in_alloca_scope() {
  %c1 = arith.constant 1 : index
  %alloc = memref.alloc() : memref<2x3xi32>
  memref.alloca_scope  {
    %0 = memref.generic_atomic_rmw %alloc[%c1, %c1] : memref<2x3xi32> {
    ^bb0(%arg0: i32):
      memref.atomic_yield %arg0 : i32
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @generic_atomic_rmw_in_alloca_scope() {
    %c1 = arith.constant 1 : index
    %alloc = memref.alloc() : memref<2x3xi32>
    memref.alloca_scope  {
      %0 = memref.generic_atomic_rmw %alloc[%c1, %c1] : memref<2x3xi32> {
      ^bb0(%arg0: i32):
        memref.atomic_yield %arg0 : i32
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "generic_atomic_rmw_in_alloca_scope", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2x3xi32>
    "memref.alloca_scope"() ({
      %2 = "memref.generic_atomic_rmw"(%1, %0, %0) ({
      ^bb0(%arg0: i32):
        "memref.atomic_yield"(%arg0) : (i32) -> ()
      }) : (memref<2x3xi32>, index, index) -> i32
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
