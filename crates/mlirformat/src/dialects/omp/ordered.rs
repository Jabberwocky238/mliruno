#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.ordered`: ordered construct without region
///
/// The ordered construct without region is a stand-alone directive that
/// specifies cross-iteration dependencies in a doacross loop nest.
///
/// The `doacross_depend_type` attribute refers to either the DEPEND(SOURCE)
/// clause or the DEPEND(SINK: vec) clause.
///
/// The `doacross_num_loops` attribute specifies the number of loops in the
/// doacross nest.
///
/// The `doacross_depend_vars` is a variadic list of operands that specifies the
/// index of the loop iterator in the doacross nest for the DEPEND(SOURCE)
/// clause or the index of the element of "vec" for the DEPEND(SINK: vec)
/// clause. It contains the operands in multiple "vec" when multiple
/// DEPEND(SINK: vec) clauses exist in one ORDERED directive.
#[mlir::op(
    "omp.ordered",
    format = "(`depend_type` `` $doacross_depend_type^)? (`depend_vec` `(` $doacross_depend_vars^ `:` type($doacross_depend_vars) `)`)? attr-dict",
    ods("doacross_depend_type" = C::DialectCases(
        "omp.clause_depend",
        Pick::OneOf(&[
            "dependsource",
            "dependsink"
        ])
    )),
    types("doacross_depend_vars" = Tp::Not(&Tp::Token))
)]
pub struct OrderedOp<'a> {
    #[slot(doacross_depend_vars_ty)]
    pub doacross_depend_vars: Vec<ValueId>,
    #[attr(dialect = "omp<clause_depend")]
    pub doacross_depend_type: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub doacross_num_loops: Option<Attribute<'a>>,
    pub doacross_depend_vars_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ordered_accept_0 {
            input: r#"func.func @omp_ordered(%arg0 : index) -> () {
  omp.wsloop ordered(1) {
    omp.loop_nest (%iv) : index = (%arg0) to (%arg0) step (%arg0) {
      omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_ordered(%arg0: index) {
    omp.wsloop ordered(1) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ordered_accept_1 {
            input: r#"llvm.func @omp_ordered(%arg0 : i32, %arg1 : i32, %arg2 : i32, %arg3 : i64,
    %arg4: i64, %arg5: i64, %arg6: i64) -> () {

  omp.ordered.region {
    omp.terminator
  }

  omp.wsloop ordered(0) {
    omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
      omp.ordered.region  {
        omp.terminator
      }
      omp.yield
    }
  }

  omp.wsloop ordered(1) {
    omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
      omp.ordered depend_type(dependsink) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}

      omp.ordered depend_type(dependsource) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}

      omp.yield
    }
  }

  omp.wsloop ordered(2) {
    omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
      omp.ordered depend_type(dependsink) depend_vec(%arg3, %arg4, %arg5, %arg6 : i64, i64, i64, i64) {doacross_num_loops = 2 : i64}

      omp.ordered depend_type(dependsource) depend_vec(%arg3, %arg4 : i64, i64) {doacross_num_loops = 2 : i64}

      omp.yield
    }
  }

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_ordered(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i64, %arg4: i64, %arg5: i64, %arg6: i64) {
    omp.ordered.region {
      omp.terminator
    }
    omp.wsloop ordered(0) {
      omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.ordered.region {
          omp.terminator
        }
        omp.yield
      }
    }
    omp.wsloop ordered(1) {
      omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.ordered depend_type(dependsink) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}
        omp.ordered depend_type(dependsource) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    omp.wsloop ordered(2) {
      omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.ordered depend_type(dependsink) depend_vec(%arg3, %arg4, %arg5, %arg6 : i64, i64, i64, i64) {doacross_num_loops = 2 : i64}
        omp.ordered depend_type(dependsource) depend_vec(%arg3, %arg4 : i64, i64) {doacross_num_loops = 2 : i64}
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i64, i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "omp_ordered", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i64, %arg4: i64, %arg5: i64, %arg6: i64):
    "omp.ordered.region"() ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 0 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg9: i32):
        "omp.ordered.region"() ({
          "omp.terminator"() : () -> ()
        }) : () -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg8: i32):
        "omp.ordered"(%arg3) <{doacross_depend_type = #omp<clause_depend(dependsink)>, doacross_num_loops = 1 : i64}> : (i64) -> ()
        "omp.ordered"(%arg3) <{doacross_depend_type = #omp<clause_depend(dependsource)>, doacross_num_loops = 1 : i64}> : (i64) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 2 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg7: i32):
        "omp.ordered"(%arg3, %arg4, %arg5, %arg6) <{doacross_depend_type = #omp<clause_depend(dependsink)>, doacross_num_loops = 2 : i64}> : (i64, i64, i64, i64) -> ()
        "omp.ordered"(%arg3, %arg4) <{doacross_depend_type = #omp<clause_depend(dependsource)>, doacross_num_loops = 2 : i64}> : (i64, i64) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ordered_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"() <{doacross_num_loops = 1 : i64}> : () -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_ordered(%arg0: index) {
    omp.wsloop ordered(1) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.ordered {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"() <{doacross_num_loops = 1 : i64}> : () -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify ordered_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.ordered' op number of variables in depend clause does not match number of iteration variables in the doacross loop"#,
        }
    }
}
