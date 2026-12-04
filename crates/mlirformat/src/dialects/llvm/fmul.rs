#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.fmul",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods("fastmathFlags" = C::Dialect("llvm.fastmath"))
)]
pub struct FMulOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fmul_accept_0 {
            input: r#"llvm.func @atomic_update_float_multi_step(%x: !llvm.ptr, %a: f32, %b: f32) {
  omp.atomic.update %x : !llvm.ptr {
  ^bb0(%xval: f32):
    %t = llvm.fmul %xval, %a : f32
    %r = llvm.fadd %t, %b : f32
    omp.yield(%r : f32)
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @atomic_update_float_multi_step(%arg0: !llvm.ptr, %arg1: f32, %arg2: f32) {
    omp.atomic.update %arg0 : !llvm.ptr {
    ^bb0(%arg3: f32):
      %0 = llvm.fmul %arg3, %arg1 : f32
      %1 = llvm.fadd %0, %arg2 : f32
      omp.yield(%1 : f32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "atomic_update_float_multi_step", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: f32, %arg2: f32):
    "omp.atomic.update"(%arg0) ({
    ^bb0(%arg3: f32):
      %0 = "llvm.fmul"(%arg3, %arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
      %1 = "llvm.fadd"(%0, %arg2) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
      "omp.yield"(%1) : (f32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fmul_accept_1 {
            input: r#"omp.declare_reduction @add_f32 : f32
init {
^bb0(%arg: f32):
  %0 = llvm.mlir.constant(0.0 : f32) : f32
  omp.yield (%0 : f32)
}
combiner {
^bb1(%arg0: f32, %arg1: f32):
  %1 = llvm.fadd %arg0, %arg1 : f32
  omp.yield (%1 : f32)
}
atomic {
^bb2(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
  %2 = llvm.load %arg3 : !llvm.ptr -> f32
  llvm.atomicrmw fadd %arg2, %2 monotonic : !llvm.ptr, f32
  omp.yield
}

omp.declare_reduction @mul_f32 : f32
init {
^bb0(%arg: f32):
  %0 = llvm.mlir.constant(1.0 : f32) : f32
  omp.yield (%0 : f32)
}
combiner {
^bb1(%arg0: f32, %arg1: f32):
  %1 = llvm.fmul %arg0, %arg1 : f32
  omp.yield (%1 : f32)
}

llvm.func @no_atomic(%lb : i64, %ub : i64, %step : i64) {
  %c1 = llvm.mlir.constant(1 : i32) : i32
  %0 = llvm.alloca %c1 x i32 : (i32) -> !llvm.ptr
  %2 = llvm.alloca %c1 x i32 : (i32) -> !llvm.ptr
  omp.parallel {
    omp.wsloop reduction(@add_f32 %0 -> %prv0, @mul_f32 %2 -> %prv1 : !llvm.ptr, !llvm.ptr) {
      omp.loop_nest (%iv) : i64 = (%lb) to (%ub) step (%step) {
        %1 = llvm.mlir.constant(2.0 : f32) : f32
        %3 = llvm.load %prv0 : !llvm.ptr -> f32
        %4 = llvm.fadd %3, %1 : f32
        llvm.store %4, %prv0 : f32, !llvm.ptr
        %5 = llvm.load %prv1 : !llvm.ptr -> f32
        %6 = llvm.fmul %5, %1 : f32
        llvm.store %6, %prv1 : f32, !llvm.ptr
        omp.yield
      }
    }
    omp.terminator
  }
  llvm.return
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
  } atomic {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg1 : !llvm.ptr -> f32
    %1 = llvm.atomicrmw fadd %arg0, %0 monotonic : !llvm.ptr, f32
    omp.yield
  }
  omp.declare_reduction @mul_f32 : f32 init {
  ^bb0(%arg0: f32):
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    omp.yield(%0 : f32)
  } combiner {
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = llvm.fmul %arg0, %arg1 : f32
    omp.yield(%0 : f32)
  }
  llvm.func @no_atomic(%arg0: i64, %arg1: i64, %arg2: i64) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x i32 : (i32) -> !llvm.ptr
    %2 = llvm.alloca %0 x i32 : (i32) -> !llvm.ptr
    omp.parallel {
      omp.wsloop reduction(@add_f32 %1 -> %arg3, @mul_f32 %2 -> %arg4 : !llvm.ptr, !llvm.ptr) {
        omp.loop_nest (%arg5) : i64 = (%arg0) to (%arg1) step (%arg2) {
          %3 = llvm.mlir.constant(2.000000e+00 : f32) : f32
          %4 = llvm.load %arg3 : !llvm.ptr -> f32
          %5 = llvm.fadd %4, %3 : f32
          llvm.store %5, %arg3 : f32, !llvm.ptr
          %6 = llvm.load %arg4 : !llvm.ptr -> f32
          %7 = llvm.fmul %6, %3 : f32
          llvm.store %7, %arg4 : f32, !llvm.ptr
          omp.yield
        }
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_f32", type = f32}> ({
  }, {
  ^bb0(%arg13: f32):
    %13 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "omp.yield"(%13) : (f32) -> ()
  }, {
  ^bb0(%arg11: f32, %arg12: f32):
    %12 = "llvm.fadd"(%arg11, %arg12) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    "omp.yield"(%12) : (f32) -> ()
  }, {
  ^bb0(%arg9: !llvm.ptr, %arg10: !llvm.ptr):
    %10 = "llvm.load"(%arg10) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
    %11 = "llvm.atomicrmw"(%arg9, %10) <{bin_op = 11 : i64, ordering = 2 : i64}> : (!llvm.ptr, f32) -> f32
    "omp.yield"() : () -> ()
  }, {
  }, {
  }) : () -> ()
  "omp.declare_reduction"() <{sym_name = "mul_f32", type = f32}> ({
  }, {
  ^bb0(%arg8: f32):
    %9 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    "omp.yield"(%9) : (f32) -> ()
  }, {
  ^bb0(%arg6: f32, %arg7: f32):
    %8 = "llvm.fmul"(%arg6, %arg7) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    "omp.yield"(%8) : (f32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "no_atomic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64, %arg1: i64, %arg2: i64):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> : (i32) -> !llvm.ptr
    %2 = "llvm.alloca"(%0) <{elem_type = i32}> : (i32) -> !llvm.ptr
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.wsloop"(%1, %2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 2, 0>, reduction_byref = array<i1: false, false>, reduction_syms = [@add_f32, @mul_f32]}> ({
      ^bb0(%arg3: !llvm.ptr, %arg4: !llvm.ptr):
        "omp.loop_nest"(%arg0, %arg1, %arg2) ({
        ^bb0(%arg5: i64):
          %3 = "llvm.mlir.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
          %4 = "llvm.load"(%arg3) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
          %5 = "llvm.fadd"(%4, %3) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
          "llvm.store"(%5, %arg3) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
          %6 = "llvm.load"(%arg4) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
          %7 = "llvm.fmul"(%6, %3) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
          "llvm.store"(%7, %arg4) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
          "omp.yield"() : () -> ()
        }) : (i64, i64, i64) -> ()
      }) : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
