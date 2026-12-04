#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.workshare.loop_wrapper`: contains loop nests to be parallelized by workshare
///
/// This operation wraps a loop nest that is marked for dividing into units of
/// work by an encompassing omp.workshare operation.
#[mlir::op(
    "omp.workshare.loop_wrapper",
    format = "$region attr-dict",
    traits(
        HasAncestor = WorkshareOp,
        HasRecursiveMemoryEffects,
        NoTerminator,
        SingleBlock
    )
)]
pub struct WorkshareLoopWrapperOp<'a> {
    pub region: RegionId,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept workshare_loop_wrapper_upstream {
            input: r#"func.func @omp_workshare_loop_wrapper(%idx : index) {
  omp.workshare {
    omp.workshare.loop_wrapper {
      omp.loop_nest (%iv) : index = (%idx) to (%idx) step (%idx) {
        omp.yield
      }
    }
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_workshare_loop_wrapper(%arg0: index) {
    omp.workshare {
      omp.workshare.loop_wrapper {
        omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
          omp.yield
        }
      }
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_workshare_loop_wrapper"}> ({
  ^bb0(%arg0: index):
    "omp.workshare"() ({
      "omp.workshare.loop_wrapper"() ({
        "omp.loop_nest"(%arg0, %arg0, %arg0) ({
        ^bb0(%arg1: index):
          "omp.yield"() : () -> ()
        }) : (index, index, index) -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
