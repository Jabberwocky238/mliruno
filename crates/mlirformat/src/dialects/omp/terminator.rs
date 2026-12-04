#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.terminator`: terminator for OpenMP regions
///
/// A terminator operation for regions that appear in the body of OpenMP
/// operation.  These regions are not expected to return any value so the
/// terminator takes no operands. The terminator op returns control to the
/// enclosing op.
#[mlir::op(
    "omp.terminator",
    format = "attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects()
)]
pub struct TerminatorOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept terminator_accept_0 {
            input: r#"llvm.func @taskgroup_plain() {
  omp.taskgroup {
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @taskgroup_plain() {
    omp.taskgroup {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "taskgroup_plain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept terminator_accept_1 {
            input: r#"llvm.func @omp_task_untied() {
  omp.task untied {
        omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_task_untied() {
    omp.task untied {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_task_untied", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.task"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, untied}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept terminator_accept_2 {
            input: r#"llvm.func @omp_sections_empty() -> () {
  omp.sections {
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_sections_empty() {
    omp.sections {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_sections_empty", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
