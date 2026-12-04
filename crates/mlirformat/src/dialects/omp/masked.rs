#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.masked`: masked construct
///
/// Masked construct allows to specify a structured block to be executed by a subset of
/// threads of the current team.
///
/// If `filter` is specified, the masked construct masks the execution of
/// the region to only the thread id filtered. Other threads executing the
/// parallel region are not expected to execute the region specified within
/// the `masked` directive. If `filter` is not specified, master thread is
/// expected to execute the region enclosed within `masked` directive.
#[mlir::op(
    "omp.masked",
    format = "oilist(`filter` `(` $filtered_thread_id `:` type($filtered_thread_id) `)`) $region attr-dict",
    types("filtered_thread_id" = Tp::Or(&[
        Tp::Int(
            None,
            None
        ),
        Tp::Index
    ]))
)]
pub struct MaskedOp<'a> {
    #[slot(filtered_thread_id_ty)]
    pub filtered_thread_id: Vec<ValueId>,
    pub region: RegionId,
    pub filtered_thread_id_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept masked_accept_0 {
            input: r#"llvm.func @test_omp_masked(%arg0: i32)-> () {
  omp.parallel {
    omp.masked filter(%arg0: i32) {
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_omp_masked(%arg0: i32) {
    omp.parallel {
      omp.masked filter(%arg0 : i32) {
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "test_omp_masked", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.masked"(%arg0) ({
        "omp.terminator"() : () -> ()
      }) : (i32) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept masked_cover_0 {
            input: r#"func.func @omp_masked(%filtered_thread_id : i32) -> () {
  "omp.masked" (%filtered_thread_id) ({
    omp.terminator
  }) : (i32) -> ()

  "omp.masked" () ({
    omp.terminator
  }) : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @omp_masked(%arg0: i32) {
    omp.masked filter(%arg0 : i32) {
      omp.terminator
    }
    omp.masked {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_masked"}> ({
  ^bb0(%arg0: i32):
    "omp.masked"(%arg0) ({
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "omp.masked"() ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
