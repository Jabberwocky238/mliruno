#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.sext",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "arg" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ]),
        "res" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ])
    )
)]
pub struct SExtOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sext_accept_0 {
            input: r#"llvm.func @callFreezeOp(%x : i32) {
  %0 = llvm.freeze %x : i32
  %1 = llvm.mlir.undef : i32
  %2 = llvm.freeze %1 : i32
  %3 = llvm.mlir.poison : i32
  %4 = llvm.freeze %3 : i32
  llvm.return
}

llvm.func @freezeUsed(%x : i32) -> i64 {
  %frozen = llvm.freeze %x : i32
  %ext = llvm.sext %frozen : i32 to i64
  llvm.return %ext : i64
}

llvm.func @boolConstArg() -> i1 {
  %0 = llvm.mlir.constant(true) : i1
  %1 = llvm.mlir.constant(false) : i1
  %2 = llvm.and %0, %1 : i1
  llvm.return %2 : i1
}

llvm.func @callFenceInst() {
  llvm.fence syncscope("agent") release
  llvm.fence release
  llvm.fence syncscope("") release
  llvm.return
}

llvm.func @passthrough() attributes {passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]]} {
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @callFreezeOp(%arg0: i32) {
    %0 = llvm.freeze %arg0 : i32
    %1 = llvm.mlir.undef : i32
    %2 = llvm.freeze %1 : i32
    %3 = llvm.mlir.poison : i32
    %4 = llvm.freeze %3 : i32
    llvm.return
  }
  llvm.func @freezeUsed(%arg0: i32) -> i64 {
    %0 = llvm.freeze %arg0 : i32
    %1 = llvm.sext %0 : i32 to i64
    llvm.return %1 : i64
  }
  llvm.func @boolConstArg() -> i1 {
    %0 = llvm.mlir.constant(true) : i1
    %1 = llvm.mlir.constant(false) : i1
    %2 = llvm.and %0, %1 : i1
    llvm.return %2 : i1
  }
  llvm.func @callFenceInst() {
    llvm.fence syncscope("agent") release
    llvm.fence release
    llvm.fence syncscope("") release
    llvm.return
  }
  llvm.func @passthrough() attributes {passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]]} {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "callFreezeOp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: i32):
    %5 = "llvm.freeze"(%arg1) : (i32) -> i32
    %6 = "llvm.mlir.undef"() : () -> i32
    %7 = "llvm.freeze"(%6) : (i32) -> i32
    %8 = "llvm.mlir.poison"() : () -> i32
    %9 = "llvm.freeze"(%8) : (i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 (i32)>, linkage = #llvm.linkage<external>, sym_name = "freezeUsed", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %3 = "llvm.freeze"(%arg0) : (i32) -> i32
    %4 = "llvm.sext"(%3) : (i32) -> i64
    "llvm.return"(%4) : (i64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i1 ()>, linkage = #llvm.linkage<external>, sym_name = "boolConstArg", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = true}> : () -> i1
    %1 = "llvm.mlir.constant"() <{value = false}> : () -> i1
    %2 = "llvm.and"(%0, %1) : (i1, i1) -> i1
    "llvm.return"(%2) : (i1) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "callFenceInst", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.fence"() <{ordering = 5 : i64, syncscope = "agent"}> : () -> ()
    "llvm.fence"() <{ordering = 5 : i64}> : () -> ()
    "llvm.fence"() <{ordering = 5 : i64, syncscope = ""}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]], sym_name = "passthrough", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sext_accept_1 {
            input: r#"llvm.func @_QPfoo(%arg0: !llvm.ptr {fir.bindc_name = "array", llvm.nocapture}, %arg1: !llvm.ptr {fir.bindc_name = "t", llvm.nocapture}) {
  %0 = llvm.mlir.constant(0 : i64) : i32
  %1 = llvm.mlir.constant(1 : i32) : i32
  %2 = llvm.mlir.constant(10 : i64) : i64
  %3 = llvm.mlir.constant(1 : i64) : i64
  %4 = llvm.alloca %3 x i32 {bindc_name = "i", pinned} : (i64) -> !llvm.ptr
  %5 = llvm.load %arg1 : !llvm.ptr -> i32
  %6 = llvm.icmp "ne" %5, %0 : i32
  %7 = llvm.trunc %2 : i64 to i32
  omp.wsloop {
    omp.simd if(%6) {
      omp.loop_nest (%arg2) : i32 = (%1) to (%7) inclusive step (%1) {
        llvm.store %arg2, %4 : i32, !llvm.ptr
        %8 = llvm.load %4 : !llvm.ptr -> i32
        %9 = llvm.sext %8 : i32 to i64
        %10 = llvm.getelementptr %arg0[%9] : (!llvm.ptr, i64) -> !llvm.ptr, i32
        llvm.store %8, %10 : i32, !llvm.ptr
        omp.yield
      }
    } {omp.composite}
  } {omp.composite}
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @_QPfoo(%arg0: !llvm.ptr {fir.bindc_name = "array", llvm.nocapture}, %arg1: !llvm.ptr {fir.bindc_name = "t", llvm.nocapture}) {
    %0 = llvm.mlir.constant(0 : i64) : i32
    %1 = llvm.mlir.constant(1 : i32) : i32
    %2 = llvm.mlir.constant(10 : i64) : i64
    %3 = llvm.mlir.constant(1 : i64) : i64
    %4 = llvm.alloca %3 x i32 {bindc_name = "i", pinned} : (i64) -> !llvm.ptr
    %5 = llvm.load %arg1 : !llvm.ptr -> i32
    %6 = llvm.icmp "ne" %5, %0 : i32
    %7 = llvm.trunc %2 : i64 to i32
    omp.wsloop {
      omp.simd if(%6) {
        omp.loop_nest (%arg2) : i32 = (%1) to (%7) inclusive step (%1) {
          llvm.store %arg2, %4 : i32, !llvm.ptr
          %8 = llvm.load %4 : !llvm.ptr -> i32
          %9 = llvm.sext %8 : i32 to i64
          %10 = llvm.getelementptr %arg0[%9] : (!llvm.ptr, i64) -> !llvm.ptr, i32
          llvm.store %8, %10 : i32, !llvm.ptr
          omp.yield
        }
      } {omp.composite}
    } {omp.composite}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "array", llvm.nocapture}, {fir.bindc_name = "t", llvm.nocapture}], function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPfoo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 10 : i64}> : () -> i64
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> {bindc_name = "i", pinned} : (i64) -> !llvm.ptr
    %5 = "llvm.load"(%arg1) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    %6 = "llvm.icmp"(%5, %0) <{predicate = 1 : i64}> : (i32, i32) -> i1
    %7 = "llvm.trunc"(%2) <{overflowFlags = 0 : i32}> : (i64) -> i32
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.simd"(%6) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0>}> ({
        "omp.loop_nest"(%1, %7, %1) <{loop_inclusive}> ({
        ^bb0(%arg2: i32):
          "llvm.store"(%arg2, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
          %8 = "llvm.load"(%4) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
          %9 = "llvm.sext"(%8) : (i32) -> i64
          %10 = "llvm.getelementptr"(%arg0, %9) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
          "llvm.store"(%8, %10) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
          "omp.yield"() : () -> ()
        }) : (i32, i32, i32) -> ()
      }) {omp.composite} : (i1) -> ()
    }) {omp.composite} : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sext_accept_2 {
            input: r#"omp.declare_reduction @add_i32 : i32
init {
^bb0(%arg0: i32):
  %c0 = llvm.mlir.constant(0 : i32) : i32
  omp.yield(%c0 : i32)
}
combiner {
^bb0(%arg0: i32, %arg1: i32):
  %s = llvm.add %arg0, %arg1 : i32
  omp.yield(%s : i32)
}

omp.declare_reduction @mul_i64 : i64
init {
^bb0(%arg0: i64):
  %c1 = llvm.mlir.constant(1 : i64) : i64
  omp.yield(%c1 : i64)
}
combiner {
^bb0(%arg0: i64, %arg1: i64):
  %p = llvm.mul %arg0, %arg1 : i64
  omp.yield(%p : i64)
}

llvm.func @taskloop_reduction_multi(%x : !llvm.ptr, %y : !llvm.ptr, %lb : i32, %ub : i32, %step : i32) {
  omp.taskloop.context reduction(@add_i32 %x -> %a, @mul_i64 %y -> %b : !llvm.ptr, !llvm.ptr) {
    omp.taskloop.wrapper {
      omp.loop_nest (%iv) : i32 = (%lb) to (%ub) step (%step) {
        %va = llvm.load %a : !llvm.ptr -> i32
        %vai = llvm.add %va, %iv : i32
        llvm.store %vai, %a : i32, !llvm.ptr
        %vb = llvm.load %b : !llvm.ptr -> i64
        %iv64 = llvm.sext %iv : i32 to i64
        %vbi = llvm.mul %vb, %iv64 : i64
        llvm.store %vbi, %b : i64, !llvm.ptr
        omp.yield
      }
    }
    omp.terminator
  } {omp.combined}
  llvm.return
}
"#,
            custom: r#"module {
  omp.declare_reduction @add_i32 : i32 init {
  ^bb0(%arg0: i32):
    %0 = llvm.mlir.constant(0 : i32) : i32
    omp.yield(%0 : i32)
  } combiner {
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = llvm.add %arg0, %arg1 : i32
    omp.yield(%0 : i32)
  }
  omp.declare_reduction @mul_i64 : i64 init {
  ^bb0(%arg0: i64):
    %0 = llvm.mlir.constant(1 : i64) : i64
    omp.yield(%0 : i64)
  } combiner {
  ^bb0(%arg0: i64, %arg1: i64):
    %0 = llvm.mul %arg0, %arg1 : i64
    omp.yield(%0 : i64)
  }
  llvm.func @taskloop_reduction_multi(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i32, %arg3: i32, %arg4: i32) {
    omp.taskloop.context reduction(@add_i32 %arg0 -> %arg5, @mul_i64 %arg1 -> %arg6 : !llvm.ptr, !llvm.ptr) {
      omp.taskloop.wrapper {
        omp.loop_nest (%arg7) : i32 = (%arg2) to (%arg3) step (%arg4) {
          %0 = llvm.load %arg5 : !llvm.ptr -> i32
          %1 = llvm.add %0, %arg7 : i32
          llvm.store %1, %arg5 : i32, !llvm.ptr
          %2 = llvm.load %arg6 : !llvm.ptr -> i64
          %3 = llvm.sext %arg7 : i32 to i64
          %4 = llvm.mul %2, %3 : i64
          llvm.store %4, %arg6 : i64, !llvm.ptr
          omp.yield
        }
      }
      omp.terminator
    } {omp.combined}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_i32", type = i32}> ({
  }, {
  ^bb0(%arg13: i32):
    %8 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.yield"(%8) : (i32) -> ()
  }, {
  ^bb0(%arg11: i32, %arg12: i32):
    %7 = "llvm.add"(%arg11, %arg12) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "omp.yield"(%7) : (i32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "omp.declare_reduction"() <{sym_name = "mul_i64", type = i64}> ({
  }, {
  ^bb0(%arg10: i64):
    %6 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    "omp.yield"(%6) : (i64) -> ()
  }, {
  ^bb0(%arg8: i64, %arg9: i64):
    %5 = "llvm.mul"(%arg8, %arg9) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    "omp.yield"(%5) : (i64) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "taskloop_reduction_multi", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i32, %arg3: i32, %arg4: i32):
    "omp.taskloop.context"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 2>, reduction_byref = array<i1: false, false>, reduction_syms = [@add_i32, @mul_i64]}> ({
    ^bb0(%arg5: !llvm.ptr, %arg6: !llvm.ptr):
      "omp.taskloop.wrapper"() ({
        "omp.loop_nest"(%arg2, %arg3, %arg4) ({
        ^bb0(%arg7: i32):
          %0 = "llvm.load"(%arg5) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
          %1 = "llvm.add"(%0, %arg7) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
          "llvm.store"(%1, %arg5) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
          %2 = "llvm.load"(%arg6) <{ordering = 0 : i64}> : (!llvm.ptr) -> i64
          %3 = "llvm.sext"(%arg7) : (i32) -> i64
          %4 = "llvm.mul"(%2, %3) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
          "llvm.store"(%4, %arg6) <{ordering = 0 : i64}> : (i64, !llvm.ptr) -> ()
          "omp.yield"() : () -> ()
        }) : (i32, i32, i32) -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) {omp.combined} : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
