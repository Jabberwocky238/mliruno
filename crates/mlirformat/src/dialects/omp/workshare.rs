#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.workshare`: workshare directive
///
/// The workshare construct divides the execution of the enclosed structured
/// block into separate units of work, and causes the threads of the team to
/// share the work such that each unit is executed only once by one thread, in
/// the context of its implicit task
///
/// This operation is used for the intermediate representation of the workshare
/// block before the work gets divided between the threads. See the flang
/// LowerWorkshare pass for details.
///
/// The optional `nowait` attribute, when present, eliminates the implicit
/// barrier at the end of the construct, so the parent operation can make
/// progress even if the child operation has not completed yet.
#[mlir::op(
    "omp.workshare",
    format = "oilist(`nowait` $nowait) $region attr-dict",
    traits(HasRecursiveMemoryEffects),
    ods("nowait" = C::Unit)
)]
pub struct WorkshareOp<'a> {
    pub nowait: bool,
    pub region: RegionId,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept workshare_upstream {
            input: r#"func.func @omp_workshare_multiple_blocks() {
  omp.workshare {
    cf.br ^bb2
    ^bb2:
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_workshare_multiple_blocks() {
    omp.workshare {
      cf.br ^bb1
    ^bb1:  // pred: ^bb0
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "omp_workshare_multiple_blocks"}> ({
    "omp.workshare"() ({
      "cf.br"()[^bb1] : () -> ()
    ^bb1:  // pred: ^bb0
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept workshare_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "omp_workshare_multiple_blocks"}> ({
    "omp.workshare"() <{nowait = unit}> ({
      "cf.br"()[^bb1] : () -> ()
    ^bb1:  // pred: ^bb0
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_workshare_multiple_blocks() {
    omp.workshare nowait {
      cf.br ^bb1
    ^bb1:  // pred: ^bb0
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "omp_workshare_multiple_blocks"}> ({
    "omp.workshare"() <{nowait}> ({
      "cf.br"()[^bb1] : () -> ()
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
