#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.cancel`: cancel directive
///
/// The cancel construct activates cancellation of the innermost enclosing
/// region of the type specified.
#[mlir::op(
    "omp.cancel",
    format = "`cancellation_construct_type` `(` custom<ClauseAttr>($cancel_directive) `)` oilist(`if` `(` $if_expr `)`) attr-dict",
    ods("cancel_directive" = C::DialectCases(
        "omp.cancellationconstructtype",
        Pick::OneOf(&[
            "parallel",
            "loop",
            "sections",
            "taskgroup"
        ])
    )),
    types("if_expr" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct CancelOp<'a> {
    #[slot(if_expr_ty)]
    pub if_expr: Vec<ValueId>,
    #[attr(dialect = "omp<cancellationconstructtype")]
    pub cancel_directive: Attribute<'a>,
    #[dtype(is = i1)]
    pub if_expr_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cancel_accept_0 {
            input: r#"llvm.func @test() {
  omp.parallel {
    omp.cancel cancellation_construct_type(parallel)
    omp.barrier
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test() {
    omp.parallel {
      omp.cancel cancellation_construct_type(parallel)
      omp.barrier
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype parallel>}> : () -> ()
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cancel_accept_1 {
            input: r#"func.func @omp_cancel_cancellation_point() -> () {
  omp.parallel {
    omp.cancel cancellation_construct_type(parallel)
    omp.cancellation_point cancellation_construct_type(parallel)
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_cancel_cancellation_point() {
    omp.parallel {
      omp.cancel cancellation_construct_type(parallel)
      omp.cancellation_point cancellation_construct_type(parallel)
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "omp_cancel_cancellation_point"}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype parallel>}> : () -> ()
      "omp.cancellation_point"() <{cancel_directive = #omp<cancellationconstructtype parallel>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cancel_accept_2 {
            input: r#"llvm.func @cancel_distribute_parallel_do(%lb : i32, %ub : i32, %step : i32) {
  omp.teams {
    omp.parallel {
      omp.distribute {
        omp.wsloop {
          omp.loop_nest (%iv) : i32 = (%lb) to (%ub) step (%step) {
            omp.cancel cancellation_construct_type(loop)
            omp.yield
          }
        } {omp.composite}
      } {omp.composite}
      omp.terminator
    } {omp.composite}
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @cancel_distribute_parallel_do(%arg0: i32, %arg1: i32, %arg2: i32) {
    omp.teams {
      omp.parallel {
        omp.distribute {
          omp.wsloop {
            omp.loop_nest (%arg3) : i32 = (%arg0) to (%arg1) step (%arg2) {
              omp.cancel cancellation_construct_type(loop)
              omp.yield
            }
          } {omp.composite}
        } {omp.composite}
        omp.terminator
      } {omp.composite}
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "cancel_distribute_parallel_do", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32):
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
        "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
          "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
            "omp.loop_nest"(%arg0, %arg1, %arg2) ({
            ^bb0(%arg3: i32):
              "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype loop>}> : () -> ()
              "omp.yield"() : () -> ()
            }) : (i32, i32, i32) -> ()
          }) {omp.composite} : () -> ()
        }) {omp.composite} : () -> ()
        "omp.terminator"() : () -> ()
      }) {omp.composite} : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cancel_cover_0 {
            input: r#"llvm.func @cancel_parallel_if(%arg0 : i1) {
  omp.parallel {
    omp.cancel cancellation_construct_type(parallel) if(%arg0)
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @cancel_parallel_if(%arg0: i1) {
    omp.parallel {
      omp.cancel cancellation_construct_type(parallel) if(%arg0)
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_parallel_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1):
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancel"(%arg0) <{cancel_directive = #omp<cancellationconstructtype parallel>}> : (i1) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
