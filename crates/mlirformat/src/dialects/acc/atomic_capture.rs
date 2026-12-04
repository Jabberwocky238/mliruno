#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The acc ops of a custom form of MLIR's C++ (`OpenACCCG.cpp`)


// ---- from acc.gen.rs ----

/// `acc.atomic.capture`: performs an atomic capture
///
/// This operation performs an atomic capture.
///
/// The region has the following allowed forms:
///
/// ```text
///   acc.atomic.capture {
///     acc.atomic.update ...
///     acc.atomic.read ...
///     acc.terminator
///   }
///
///   acc.atomic.capture {
///     acc.atomic.read ...
///     acc.atomic.update ...
///     acc.terminator
///   }
///
///   acc.atomic.capture {
///     acc.atomic.read ...
///     acc.atomic.write ...
///     acc.terminator
///   }
/// ```
#[mlir::op(
    "acc.atomic.capture",
    format = "oilist(`if` `(` $ifCond `)`) $region attr-dict",
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = TerminatorOp
    ),
    types("ifCond" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct AtomicCaptureOp<'a> {
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    pub region: RegionId,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomic_capture_accept_0 {
            input: r#"func.func @test_parallel_if_atomic_capture(%x: memref<i32>, %v: memref<i32>, %cond: i1) {
  %c1_i32 = arith.constant 1 : i32
  acc.parallel if(%cond) {
    acc.atomic.capture {
      acc.atomic.update %x : memref<i32> {
      ^bb0(%arg: i32):
        %r = arith.addi %arg, %c1_i32 : i32
        acc.yield %r : i32
      }
      acc.atomic.read %v = %x : memref<i32>, memref<i32>, i32
    }
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_parallel_if_atomic_capture(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: i1) {
    %c1_i32 = arith.constant 1 : i32
    acc.parallel if(%arg2) {
      acc.atomic.capture {
        acc.atomic.update %arg0 : memref<i32> {
        ^bb0(%arg3: i32):
          %0 = arith.addi %arg3, %c1_i32 : i32
          acc.yield %0 : i32
        }
        acc.atomic.read %arg1 = %arg0 : memref<i32>, memref<i32>, i32
      }
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>, i1) -> (), sym_name = "test_parallel_if_atomic_capture"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "acc.parallel"(%arg2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0>}> ({
      "acc.atomic.capture"() ({
        "acc.atomic.update"(%arg0) ({
        ^bb0(%arg3: i32):
          %1 = "arith.addi"(%arg3, %0) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
          "acc.yield"(%1) : (i32) -> ()
        }) : (memref<i32>) -> ()
        "acc.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
        "acc.terminator"() : () -> ()
      }) : () -> ()
      "acc.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_capture_accept_1 {
            input: r#"func.func @acc_atomic_capture(%v: memref<i32>, %x: memref<i32>, %expr: i32) {
  acc.atomic.capture {
    acc.atomic.update %x : memref<i32> {
    ^bb0(%xval: i32):
      %newval = llvm.add %xval, %expr : i32
      acc.yield %newval : i32
    }
    acc.atomic.read %v = %x : memref<i32>, memref<i32>, i32
  }
  acc.atomic.capture {
    acc.atomic.read %v = %x : memref<i32>, memref<i32>, i32
    acc.atomic.update %x : memref<i32> {
    ^bb0(%xval: i32):
      %newval = llvm.add %xval, %expr : i32
      acc.yield %newval : i32
    }
  }
  acc.atomic.capture {
    acc.atomic.read %v = %x : memref<i32>, memref<i32>, i32
    acc.atomic.write %x = %expr : memref<i32>, i32
  }

  %ifCond = arith.constant true
  acc.atomic.capture if (%ifCond) {
    acc.atomic.read %v = %x : memref<i32>, memref<i32>, i32
    acc.atomic.write %x = %expr : memref<i32>, i32
  }

  return
}
"#,
            custom: r#"module {
  func.func @acc_atomic_capture(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: i32) {
    acc.atomic.capture {
      acc.atomic.update %arg1 : memref<i32> {
      ^bb0(%arg3: i32):
        %0 = llvm.add %arg3, %arg2 : i32
        acc.yield %0 : i32
      }
      acc.atomic.read %arg0 = %arg1 : memref<i32>, memref<i32>, i32
    }
    acc.atomic.capture {
      acc.atomic.read %arg0 = %arg1 : memref<i32>, memref<i32>, i32
      acc.atomic.update %arg1 : memref<i32> {
      ^bb0(%arg3: i32):
        %0 = llvm.add %arg3, %arg2 : i32
        acc.yield %0 : i32
      }
    }
    acc.atomic.capture {
      acc.atomic.read %arg0 = %arg1 : memref<i32>, memref<i32>, i32
      acc.atomic.write %arg1 = %arg2 : memref<i32>, i32
    }
    %true = arith.constant true
    acc.atomic.capture if(%true) {
      acc.atomic.read %arg0 = %arg1 : memref<i32>, memref<i32>, i32
      acc.atomic.write %arg1 = %arg2 : memref<i32>, i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>, i32) -> (), sym_name = "acc_atomic_capture"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: i32):
    "acc.atomic.capture"() ({
      "acc.atomic.update"(%arg1) ({
      ^bb0(%arg4: i32):
        %2 = "llvm.add"(%arg4, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        "acc.yield"(%2) : (i32) -> ()
      }) : (memref<i32>) -> ()
      "acc.atomic.read"(%arg1, %arg0) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "acc.atomic.capture"() ({
      "acc.atomic.read"(%arg1, %arg0) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
      "acc.atomic.update"(%arg1) ({
      ^bb0(%arg3: i32):
        %1 = "llvm.add"(%arg3, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        "acc.yield"(%1) : (i32) -> ()
      }) : (memref<i32>) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "acc.atomic.capture"() ({
      "acc.atomic.read"(%arg1, %arg0) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
      "acc.atomic.write"(%arg1, %arg2) : (memref<i32>, i32) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    %0 = "arith.constant"() <{value = true}> : () -> i1
    "acc.atomic.capture"(%0) ({
      "acc.atomic.read"(%arg1, %arg0) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
      "acc.atomic.write"(%arg1, %arg2) : (memref<i32>, i32) -> ()
      "acc.terminator"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
