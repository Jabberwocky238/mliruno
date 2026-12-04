#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.flush`: flush construct
///
/// The flush construct executes the OpenMP flush operation. This operation
/// makes a thread's temporary view of memory consistent with memory and
/// enforces an order on the memory operations of the variables explicitly
/// specified or implied.
#[mlir::op(
    "omp.flush",
    format = "(`(` $varList^ `:` type($varList) `)`)? attr-dict",
    types("varList" = Tp::Not(&Tp::Token))
)]
pub struct FlushOp<'a> {
    #[slot(var_list_ty, name = "varList")]
    pub var_list: Vec<ValueId>,
    pub var_list_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept flush_accept_0 {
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
        accept flush_cover_0 {
            input: r#"func.func @omp_flush(%arg0 : memref<i32>) -> () {
  // Test without data var
  omp.flush

  // Test with one data var
  omp.flush(%arg0 : memref<i32>)

  // Test with two data var
  omp.flush(%arg0, %arg0: memref<i32>, memref<i32>)

  return
}
"#,
            custom: r#"module {
  func.func @omp_flush(%arg0: memref<i32>) {
    omp.flush
    omp.flush(%arg0 : memref<i32>)
    omp.flush(%arg0, %arg0 : memref<i32>, memref<i32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "omp_flush"}> ({
  ^bb0(%arg0: memref<i32>):
    "omp.flush"() : () -> ()
    "omp.flush"(%arg0) : (memref<i32>) -> ()
    "omp.flush"(%arg0, %arg0) : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
