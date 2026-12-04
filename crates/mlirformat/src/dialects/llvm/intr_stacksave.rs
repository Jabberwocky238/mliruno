#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.stacksave",
    format = "attr-dict `:` qualified(type($res))",
    results(res)
)]
pub struct StackSaveOp<'a> {
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_stacksave_accept_0 {
            input: r#"module {

  func.func @f() {
    return
  ^bb1:  // no predecessors
    omp.parallel   {
      %0 = llvm.intr.stacksave : !llvm.ptr
      llvm.br ^bb1
    ^bb1:  // pred: ^bb0
      omp.terminator
    }
    return
  }

}
"#,
            custom: r#"module {
  func.func @f() {
    return
  ^bb1:  // no predecessors
    omp.parallel {
      %0 = llvm.intr.stacksave : !llvm.ptr
      llvm.br ^bb1
    ^bb1:  // pred: ^bb0
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "func.return"() : () -> ()
  ^bb1:  // no predecessors
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      %0 = "llvm.intr.stacksave"() : () -> !llvm.ptr
      "llvm.br"()[^bb1] : () -> ()
    ^bb1:  // pred: ^bb0
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
