#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.scan`: scan directive
///
/// The scan directive allows to specify scan reductions. It should be
/// enclosed within a parent directive along with which a reduction clause
/// with `inscan` modifier must be specified. The scan directive allows to
/// split code blocks into input phase and scan phase in the region
/// enclosed by the parent.
///
/// The inclusive clause is used on a separating directive that separates a
/// structured block into two structured block sequences. If it is specified,
/// the input phase includes the preceding structured block sequence and the
/// scan phase includes the following structured block sequence.
///
/// The `inclusive_vars` is a variadic list of operands that specifies the
/// scan-reduction accumulator symbols.
///
/// The exclusive clause is used on a separating directive that separates a
/// structured block into two structured block sequences. If it
/// is specified, the input phase excludes the preceding structured block
/// sequence and instead includes the following structured block sequence,
/// while the scan phase includes the preceding structured block sequence.
///
/// The `exclusive_vars` is a variadic list of operands that specifies the
/// scan-reduction accumulator symbols.
#[mlir::op(
    "omp.scan",
    format = "oilist(`inclusive` `(` $inclusive_vars `:` type($inclusive_vars) `)` | `exclusive` `(` $exclusive_vars `:` type($exclusive_vars) `)`) attr-dict",
    traits(AttrSizedOperandSegments),
    effects(write(op)),
    types(
        "inclusive_vars" = Tp::Not(&Tp::Token),
        "exclusive_vars" = Tp::Not(&Tp::Token)
    )
)]
pub struct ScanOp<'a> {
    #[slot(inclusive_vars_ty)]
    pub inclusive_vars: Vec<ValueId>,
    #[slot(exclusive_vars_ty)]
    pub exclusive_vars: Vec<ValueId>,
    pub inclusive_vars_ty: Vec<Type<'a>>,
    pub exclusive_vars_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scan_hand {
            input: r#"omp.declare_reduction @add_f32 : f32 init {
^bb0(%arg: f32):
  %0 = llvm.mlir.constant(0.0 : f32) : f32
  omp.yield (%0 : f32)
} combiner {
^bb1(%arg0: f32, %arg1: f32):
  %1 = llvm.fadd %arg0, %arg1 : f32
  omp.yield (%1 : f32)
}

func.func @f(%lb: index, %ub: index, %step: index, %p: !llvm.ptr) {
  omp.wsloop reduction(mod: inscan, @add_f32 %p -> %prv : !llvm.ptr) {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.scan inclusive(%prv : !llvm.ptr)
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  omp.declare_reduction @add_f32 : f32 init {
  ^bb0(%arg0: f32):
    %0 = llvm.mlir.constant(0.000000e+00 : f32) : f32
    omp.yield(%0 : f32)
  } combiner {
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = llvm.fadd %arg0, %arg1 : f32
    omp.yield(%0 : f32)
  }
  func.func @f(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    omp.wsloop reduction(mod: inscan, @add_f32 %arg3 -> %arg4 : !llvm.ptr) {
      omp.loop_nest (%arg5) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.scan inclusive(%arg4 : !llvm.ptr)
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_f32", type = f32}> ({
  }, {
  ^bb0(%arg8: f32):
    %1 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "omp.yield"(%1) : (f32) -> ()
  }, {
  ^bb0(%arg6: f32, %arg7: f32):
    %0 = "llvm.fadd"(%arg6, %arg7) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    "omp.yield"(%0) : (f32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index, !llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr):
    "omp.wsloop"(%arg3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0>, reduction_byref = array<i1: false>, reduction_mod = #omp<reduction_modifier(inscan)>, reduction_syms = [@add_f32]}> ({
    ^bb0(%arg4: !llvm.ptr):
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.scan"(%arg4) <{operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scan_variant_hand_cover_0 {
            input: r#"omp.declare_reduction @add_f32 : f32 init {
^bb0(%arg: f32):
  %0 = llvm.mlir.constant(0.0 : f32) : f32
  omp.yield (%0 : f32)
} combiner {
^bb1(%arg0: f32, %arg1: f32):
  %1 = llvm.fadd %arg0, %arg1 : f32
  omp.yield (%1 : f32)
}

func.func @f(%lb: index, %ub: index, %step: index, %p: !llvm.ptr) {
  omp.wsloop reduction(mod: inscan, @add_f32 %p -> %prv : !llvm.ptr) {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.scan exclusive(%prv : !llvm.ptr)
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  omp.declare_reduction @add_f32 : f32 init {
  ^bb0(%arg0: f32):
    %0 = llvm.mlir.constant(0.000000e+00 : f32) : f32
    omp.yield(%0 : f32)
  } combiner {
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = llvm.fadd %arg0, %arg1 : f32
    omp.yield(%0 : f32)
  }
  func.func @f(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    omp.wsloop reduction(mod: inscan, @add_f32 %arg3 -> %arg4 : !llvm.ptr) {
      omp.loop_nest (%arg5) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.scan exclusive(%arg4 : !llvm.ptr)
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_f32", type = f32}> ({
  }, {
  ^bb0(%arg8: f32):
    %1 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "omp.yield"(%1) : (f32) -> ()
  }, {
  ^bb0(%arg6: f32, %arg7: f32):
    %0 = "llvm.fadd"(%arg6, %arg7) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    "omp.yield"(%0) : (f32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index, !llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr):
    "omp.wsloop"(%arg3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0>, reduction_byref = array<i1: false>, reduction_mod = #omp<reduction_modifier(inscan)>, reduction_syms = [@add_f32]}> ({
    ^bb0(%arg4: !llvm.ptr):
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.scan"(%arg4) <{operandSegmentSizes = array<i32: 0, 1>}> : (!llvm.ptr) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
