#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.taskyield`: taskyield construct
///
/// The taskyield construct specifies that the current task can be suspended
/// in favor of execution of a different task.
#[mlir::op(
    "omp.taskyield",
    format = "attr-dict"
)]
pub struct TaskyieldOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept taskyield_accept_0 {
            input: r#"func.func @branch_loop() {
  %start = arith.constant 0 : index
  %end = arith.constant 0 : index
  omp.parallel {
    cf.br ^bb1(%start, %end : index, index)
  ^bb1(%0: index, %1: index):
    %2 = arith.cmpi slt, %0, %1 : index
    cf.cond_br %2, ^bb2(%end, %end : index, index), ^bb3
  ^bb2(%3: index, %4: index):
    cf.br ^bb1(%3, %4 : index, index)
  ^bb3:
    omp.flush
    omp.barrier
    omp.taskwait
    omp.taskyield
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @branch_loop() {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    omp.parallel {
      cf.br ^bb1(%c0, %c0_0 : index, index)
    ^bb1(%0: index, %1: index):  // 2 preds: ^bb0, ^bb2
      %2 = arith.cmpi slt, %0, %1 : index
      cf.cond_br %2, ^bb2(%c0_0, %c0_0 : index, index), ^bb3
    ^bb2(%3: index, %4: index):  // pred: ^bb1
      cf.br ^bb1(%3, %4 : index, index)
    ^bb3:  // pred: ^bb1
      omp.flush
      omp.barrier
      omp.taskwait
      omp.taskyield
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_loop"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "cf.br"(%0, %1)[^bb1] : (index, index) -> ()
    ^bb1(%2: index, %3: index):  // 2 preds: ^bb0, ^bb2
      %4 = "arith.cmpi"(%2, %3) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%4, %1, %1)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, index, index) -> ()
    ^bb2(%5: index, %6: index):  // pred: ^bb1
      "cf.br"(%5, %6)[^bb1] : (index, index) -> ()
    ^bb3:  // pred: ^bb1
      "omp.flush"() : () -> ()
      "omp.barrier"() : () -> ()
      "omp.taskwait"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.taskyield"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
