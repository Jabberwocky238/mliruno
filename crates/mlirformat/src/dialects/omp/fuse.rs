#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.fuse`: OpenMP fuse operation
///
/// Represents the OpenMP fuse directive introduced in OpenMP 6.0.
///
/// The construct takes a loop sequence and merges the loops specifed by the
/// `looprange` clause and generates a loop sequence with the loops before the
/// `first` attribute untouched, the generated fused loop, and the loops after
/// the the `first` + `count` attributes untouched mantaining the orignal
/// order. If the `looprange` clause is not present all the loops in the
/// sequence are fused generating a single loop.
/// Each logical iteration of the fused loop executes a logical iteration of
/// each affected loop. The fused loop has the number of logical iterations
/// equal to the affected loop with most logical iterations.
///
/// The `first` and `count` attributes of the `looprange` clause are constant
/// and known beforehand if present.
///
/// The `looprange` clause contains a range that represent the loops affected
/// by a loop fusion. The `first` attribute is the first loop of the sequence
/// that will be affected and the `count` attribute is the number of loops that
/// are affected by the loop fusion.
#[mlir::op(
    "omp.fuse",
    verifier,
    format = "custom<LoopTransformClis>($generatees, $applyees) oilist(`looprange` `(` `first` `=` $first `,` `count` `=` $count `)`) attr-dict",
    traits(AttrSizedOperandSegments),
    ods(
        "first" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "count" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    types(
        "generatees" = Tp::Dialect("omp.cli"),
        "applyees" = Tp::Dialect("omp.cli")
    )
)]
pub struct FuseOp<'a> {
    #[slot(generatees_ty)]
    pub generatees: Vec<ValueId>,
    #[slot(applyees_ty)]
    pub applyees: Vec<ValueId>,
    #[attr(int = "i64")]
    pub first: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub count: Option<Attribute<'a>>,
    #[dtype(is = "!omp.cli")]
    pub generatees_ty: Type<'a>,
    #[dtype(is = "!omp.cli")]
    pub applyees_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for FuseOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if super::Rules::group_size(ssa, op, "applyees") < 2 {
                return Err("must apply to at least two loops".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fuse_accept_0 {
            input: r#"llvm.func @fuse_trivial_loops(%baseptr: !llvm.ptr, %tc1: i32, %tc2: i32) -> () {
  %literal_cli1 = omp.new_cli
  omp.canonical_loop(%literal_cli1) %iv1 : i32 in range(%tc1) {
    %ptr = llvm.getelementptr inbounds %baseptr[%iv1] : (!llvm.ptr, i32) -> !llvm.ptr, f32
    %val = llvm.mlir.constant(42.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  %literal_cli2 = omp.new_cli
  omp.canonical_loop(%literal_cli2) %iv2 : i32 in range(%tc2) {
    %ptr = llvm.getelementptr inbounds %baseptr[%iv2] : (!llvm.ptr, i32) -> !llvm.ptr, f32
    %val = llvm.mlir.constant(21.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  omp.fuse <- (%literal_cli1, %literal_cli2)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @fuse_trivial_loops(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    %canonloop_s0 = omp.new_cli
    omp.canonical_loop(%canonloop_s0) %iv_s0 : i32 in range(%arg1) {
      %0 = llvm.getelementptr inbounds %arg0[%iv_s0] : (!llvm.ptr, i32) -> !llvm.ptr, f32
      %1 = llvm.mlir.constant(4.200000e+01 : f32) : f32
      llvm.store %1, %0 : f32, !llvm.ptr
      omp.terminator
    }
    %canonloop_s1 = omp.new_cli
    omp.canonical_loop(%canonloop_s1) %iv_s1 : i32 in range(%arg2) {
      %0 = llvm.getelementptr inbounds %arg0[%iv_s1] : (!llvm.ptr, i32) -> !llvm.ptr, f32
      %1 = llvm.mlir.constant(2.100000e+01 : f32) : f32
      llvm.store %1, %0 : f32, !llvm.ptr
      omp.terminator
    }
    omp.fuse  <- (%canonloop_s0, %canonloop_s1)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "fuse_trivial_loops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg1, %0) ({
    ^bb0(%arg4: i32):
      %4 = "llvm.getelementptr"(%arg0, %arg4) <{elem_type = f32, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
      %5 = "llvm.mlir.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "llvm.store"(%5, %4) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    %1 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg2, %1) ({
    ^bb0(%arg3: i32):
      %2 = "llvm.getelementptr"(%arg0, %arg3) <{elem_type = f32, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
      %3 = "llvm.mlir.constant"() <{value = 2.100000e+01 : f32}> : () -> f32
      "llvm.store"(%3, %2) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.fuse"(%0, %1) <{operandSegmentSizes = array<i32: 0, 2>}> : (!omp.cli, !omp.cli) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fuse_accept_1 {
            input: r#"llvm.func @fuse_looprange_loops(%baseptr: !llvm.ptr, %tc1: i32, %tc2: i32, %tc3: i32) -> () {
  %literal_cli1 = omp.new_cli
  omp.canonical_loop(%literal_cli1) %iv1 : i32 in range(%tc1) {
    %ptr = llvm.getelementptr inbounds %baseptr[%iv1] : (!llvm.ptr, i32) -> !llvm.ptr, f32
    %val = llvm.mlir.constant(42.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  %literal_cli2 = omp.new_cli
  omp.canonical_loop(%literal_cli2) %iv2 : i32 in range(%tc2) {
    %ptr = llvm.getelementptr inbounds %baseptr[%iv2] : (!llvm.ptr, i32) -> !llvm.ptr, f32
    %val = llvm.mlir.constant(21.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  %literal_cli3 = omp.new_cli
  omp.canonical_loop(%literal_cli3) %iv3 : i32 in range(%tc3) {
    %ptr = llvm.getelementptr inbounds %baseptr[%iv3] : (!llvm.ptr, i32) -> !llvm.ptr, f32
    %val = llvm.mlir.constant(63.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  omp.fuse <- (%literal_cli1, %literal_cli2, %literal_cli3) looprange(first = 1, count = 2)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @fuse_looprange_loops(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: i32) {
    %canonloop_s0 = omp.new_cli
    omp.canonical_loop(%canonloop_s0) %iv_s0 : i32 in range(%arg1) {
      %0 = llvm.getelementptr inbounds %arg0[%iv_s0] : (!llvm.ptr, i32) -> !llvm.ptr, f32
      %1 = llvm.mlir.constant(4.200000e+01 : f32) : f32
      llvm.store %1, %0 : f32, !llvm.ptr
      omp.terminator
    }
    %canonloop_s1 = omp.new_cli
    omp.canonical_loop(%canonloop_s1) %iv_s1 : i32 in range(%arg2) {
      %0 = llvm.getelementptr inbounds %arg0[%iv_s1] : (!llvm.ptr, i32) -> !llvm.ptr, f32
      %1 = llvm.mlir.constant(2.100000e+01 : f32) : f32
      llvm.store %1, %0 : f32, !llvm.ptr
      omp.terminator
    }
    %canonloop_s2 = omp.new_cli
    omp.canonical_loop(%canonloop_s2) %iv_s2 : i32 in range(%arg3) {
      %0 = llvm.getelementptr inbounds %arg0[%iv_s2] : (!llvm.ptr, i32) -> !llvm.ptr, f32
      %1 = llvm.mlir.constant(6.300000e+01 : f32) : f32
      llvm.store %1, %0 : f32, !llvm.ptr
      omp.terminator
    }
    omp.fuse  <- (%canonloop_s0, %canonloop_s1, %canonloop_s2) looprange(first = 1, count = 2)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "fuse_looprange_loops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg1, %0) ({
    ^bb0(%arg6: i32):
      %7 = "llvm.getelementptr"(%arg0, %arg6) <{elem_type = f32, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
      %8 = "llvm.mlir.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "llvm.store"(%8, %7) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    %1 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg2, %1) ({
    ^bb0(%arg5: i32):
      %5 = "llvm.getelementptr"(%arg0, %arg5) <{elem_type = f32, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
      %6 = "llvm.mlir.constant"() <{value = 2.100000e+01 : f32}> : () -> f32
      "llvm.store"(%6, %5) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    %2 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg3, %2) ({
    ^bb0(%arg4: i32):
      %3 = "llvm.getelementptr"(%arg0, %arg4) <{elem_type = f32, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
      %4 = "llvm.mlir.constant"() <{value = 6.300000e+01 : f32}> : () -> f32
      "llvm.store"(%4, %3) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.fuse"(%0, %1, %2) <{count = 2 : i64, first = 1 : i64, operandSegmentSizes = array<i32: 0, 3>}> : (!omp.cli, !omp.cli, !omp.cli) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fuse_cover_0 {
            input: r#"func.func @omp_fuse_pretty(%tc1 : i32, %tc2 : i32) -> () {
  %canonloop_s0 = omp.new_cli
  %canonloop_s1 = omp.new_cli
  %fused = omp.new_cli
  omp.canonical_loop (%canonloop_s0) %iv_s0 : i32 in range(%tc1) {
      omp.terminator
  }
  omp.canonical_loop (%canonloop_s1) %iv_s1 : i32 in range(%tc2) {
      omp.terminator
  }
  omp.fuse(%fused) <- (%canonloop_s0, %canonloop_s1) 
  return
}

// Specifying the generatees for omp.fuse is optional
"#,
            custom: r#"module {
  func.func @omp_fuse_pretty(%arg0: i32, %arg1: i32) {
    %canonloop_s0 = omp.new_cli
    %canonloop_s1 = omp.new_cli
    %fused = omp.new_cli
    omp.canonical_loop(%canonloop_s0) %iv_s0 : i32 in range(%arg0) {
      omp.terminator
    }
    omp.canonical_loop(%canonloop_s1) %iv_s1 : i32 in range(%arg1) {
      omp.terminator
    }
    omp.fuse (%fused) <- (%canonloop_s0, %canonloop_s1)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "omp_fuse_pretty"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    %1 = "omp.new_cli"() : () -> !omp.cli
    %2 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg0, %0) ({
    ^bb0(%arg3: i32):
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.canonical_loop"(%arg1, %1) ({
    ^bb0(%arg2: i32):
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.fuse"(%2, %0, %1) <{operandSegmentSizes = array<i32: 1, 2>}> : (!omp.cli, !omp.cli, !omp.cli) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify fuse_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "fuse_trivial_loops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg1, %0) ({
    ^bb0(%arg4: i32):
      %4 = "llvm.getelementptr"(%arg0, %arg4) <{elem_type = f32, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
      %5 = "llvm.mlir.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "llvm.store"(%5, %4) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    %1 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg2, %1) ({
    ^bb0(%arg3: i32):
      %2 = "llvm.getelementptr"(%arg0, %arg3) <{elem_type = f32, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
      %3 = "llvm.mlir.constant"() <{value = 2.100000e+01 : f32}> : () -> f32
      "llvm.store"(%3, %2) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.fuse"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.fuse' op must apply to at least two loops"#,
        }
    }
}
