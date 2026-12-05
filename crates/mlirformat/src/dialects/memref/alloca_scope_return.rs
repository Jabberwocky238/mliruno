#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.alloca_scope.return`: terminator for alloca_scope operation
///
/// `memref.alloca_scope.return` operation returns zero or more SSA values
/// from the region within `memref.alloca_scope`. If no values are returned,
/// the return operation may be omitted. Otherwise, it has to be present
/// to indicate which values are going to be returned. For example:
///
/// ```mlir
/// memref.alloca_scope.return %value : f32
/// ```
#[mlir::op(
    "memref.alloca_scope.return",
    format = "attr-dict ($results^ `:` type($results))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [crate::dialects::memref::AllocaScopeOp],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("results" = Tp::Not(&Tp::Token))
)]
pub struct AllocaScopeReturnOp<'a> {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept alloca_scope_return_accept_0 {
            input: r#"module {
  func.func @test_zero_operands(%I: memref<10xindex>, %I2: memref<10xf32>) {
    %v0 = arith.constant 0 : index
    %result = memref.alloca_scope -> index {
      %c = arith.addi %v0, %v0 : index
      memref.store %c, %I[%v0] : memref<10xindex>
      memref.alloca_scope.return %c: index
    }
    func.return
  }
}
"#,
            custom: r#"module {
  func.func @test_zero_operands(%arg0: memref<10xindex>, %arg1: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %0 = memref.alloca_scope  -> (index) {
      %1 = arith.addi %c0, %c0 : index
      memref.store %1, %arg0[%c0] : memref<10xindex>
      memref.alloca_scope.return %1 : index
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xindex>, memref<10xf32>) -> (), sym_name = "test_zero_operands"}> ({
  ^bb0(%arg0: memref<10xindex>, %arg1: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloca_scope"() ({
      %2 = "arith.addi"(%0, %0) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "memref.store"(%2, %arg0, %0) : (index, memref<10xindex>, index) -> ()
      "memref.alloca_scope.return"(%2) : (index) -> ()
    }) : () -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloca_scope_return_accept_1 {
            input: r#"func.func @empty() {
  memref.alloca_scope {
    memref.alloca_scope.return
  }
  return
}

func.func @returns_nothing(%b: f32) {
  %a = arith.constant 10.0 : f32
  memref.alloca_scope {
    %c = arith.addf %a, %b : f32
    memref.alloca_scope.return
  }
  return
}

func.func @returns_one_value(%b: f32) -> f32 {
  %a = arith.constant 10.0 : f32
  %result = memref.alloca_scope -> f32 {
    %c = arith.addf %a, %b : f32
    memref.alloca_scope.return %c: f32
  }
  return %result : f32
}

func.func @returns_multiple_values(%b: f32) -> f32 {
  %a = arith.constant 10.0 : f32
  %result1, %result2 = memref.alloca_scope -> (f32, f32) {
    %c = arith.addf %a, %b : f32
    %d = arith.subf %a, %b : f32
    memref.alloca_scope.return %c, %d: f32, f32
  }
  %result = arith.addf %result1, %result2 : f32
  return %result : f32
}
"#,
            custom: r#"module {
  func.func @empty() {
    memref.alloca_scope  {
    }
    return
  }
  func.func @returns_nothing(%arg0: f32) {
    %cst = arith.constant 1.000000e+01 : f32
    memref.alloca_scope  {
      %0 = arith.addf %cst, %arg0 : f32
    }
    return
  }
  func.func @returns_one_value(%arg0: f32) -> f32 {
    %cst = arith.constant 1.000000e+01 : f32
    %0 = memref.alloca_scope  -> (f32) {
      %1 = arith.addf %cst, %arg0 : f32
      memref.alloca_scope.return %1 : f32
    }
    return %0 : f32
  }
  func.func @returns_multiple_values(%arg0: f32) -> f32 {
    %cst = arith.constant 1.000000e+01 : f32
    %0:2 = memref.alloca_scope  -> (f32, f32) {
      %2 = arith.addf %cst, %arg0 : f32
      %3 = arith.subf %cst, %arg0 : f32
      memref.alloca_scope.return %2, %3 : f32, f32
    }
    %1 = arith.addf %0#0, %0#1 : f32
    return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "empty"}> ({
    "memref.alloca_scope"() ({
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "returns_nothing"}> ({
  ^bb0(%arg2: f32):
    %8 = "arith.constant"() <{value = 1.000000e+01 : f32}> : () -> f32
    "memref.alloca_scope"() ({
      %9 = "arith.addf"(%8, %arg2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "returns_one_value"}> ({
  ^bb0(%arg1: f32):
    %5 = "arith.constant"() <{value = 1.000000e+01 : f32}> : () -> f32
    %6 = "memref.alloca_scope"() ({
      %7 = "arith.addf"(%5, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "memref.alloca_scope.return"(%7) : (f32) -> ()
    }) : () -> f32
    "func.return"(%6) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "returns_multiple_values"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 1.000000e+01 : f32}> : () -> f32
    %1:2 = "memref.alloca_scope"() ({
      %3 = "arith.addf"(%0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.subf"(%0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "memref.alloca_scope.return"(%3, %4) : (f32, f32) -> ()
    }) : () -> (f32, f32)
    %2 = "arith.addf"(%1#0, %1#1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::RegionBranchTerminatorOpInterface<'a> for AllocaScopeReturnOp<'a> {}
