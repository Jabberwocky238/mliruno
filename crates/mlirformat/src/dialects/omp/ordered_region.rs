#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.ordered.region`: ordered construct with region
///
/// The ordered construct with region specifies a structured block in a
/// worksharing-loop, SIMD, or worksharing-loop SIMD region that is executed in
/// the order of the loop iterations.
///
/// The `par_level_simd` attribute corresponds to the simd clause specified. If
/// it is not present, it behaves as if the threads clause is specified or no
/// clause is specified.
#[mlir::op(
    "omp.ordered.region",
    format = "oilist(`par_level_simd` $par_level_simd) $region attr-dict",
    ods("par_level_simd" = C::Unit)
)]
pub struct OrderedRegionOp<'a> {
    pub par_level_simd: bool,
    pub region: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ordered_region_accept_0 {
            input: r#"llvm.func @sub_() {
  %0 = llvm.mlir.constant(0 : index) : i64
  %1 = llvm.mlir.constant(1 : index) : i64
  %2 = llvm.mlir.constant(1 : i64) : i64
  %3 = llvm.alloca %2 x i32 {bindc_name = "i", in_type = i32, operandSegmentSizes = array<i32: 0, 0>, uniq_name = "_QFsubEi"} : (i64) -> !llvm.ptr
  omp.ordered.region {
    %4 = llvm.trunc %1 : i64 to i32
    llvm.br ^bb1(%4, %1 : i32, i64)
  ^bb1(%5: i32, %6: i64):  // 2 preds: ^bb0, ^bb2
    %7 = llvm.icmp "sgt" %6, %0 : i64
    llvm.cond_br %7, ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    llvm.store %5, %3 : i32, !llvm.ptr
    %8 = llvm.load %3 : !llvm.ptr -> i32
    %9 = arith.addi %8, %4 : i32
    %10 = arith.subi %6, %1 : i64
    llvm.br ^bb1(%9, %10 : i32, i64)
  ^bb3:  // pred: ^bb1
    llvm.store %5, %3 : i32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @sub_() {
    %0 = llvm.mlir.constant(0 : index) : i64
    %1 = llvm.mlir.constant(1 : index) : i64
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x i32 {bindc_name = "i", in_type = i32, operandSegmentSizes = array<i32: 0, 0>, uniq_name = "_QFsubEi"} : (i64) -> !llvm.ptr
    omp.ordered.region {
      %4 = llvm.trunc %1 : i64 to i32
      llvm.br ^bb1(%4, %1 : i32, i64)
    ^bb1(%5: i32, %6: i64):  // 2 preds: ^bb0, ^bb2
      %7 = llvm.icmp "sgt" %6, %0 : i64
      llvm.cond_br %7, ^bb2, ^bb3
    ^bb2:  // pred: ^bb1
      llvm.store %5, %3 : i32, !llvm.ptr
      %8 = llvm.load %3 : !llvm.ptr -> i32
      %9 = arith.addi %8, %4 : i32
      %10 = arith.subi %6, %1 : i64
      llvm.br ^bb1(%9, %10 : i32, i64)
    ^bb3:  // pred: ^bb1
      llvm.store %5, %3 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "sub_", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %3 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "i", in_type = i32, operandSegmentSizes = array<i32: 0, 0>, uniq_name = "_QFsubEi"} : (i64) -> !llvm.ptr
    "omp.ordered.region"() ({
      %4 = "llvm.trunc"(%1) <{overflowFlags = 0 : i32}> : (i64) -> i32
      "llvm.br"(%4, %1)[^bb1] : (i32, i64) -> ()
    ^bb1(%5: i32, %6: i64):  // 2 preds: ^bb0, ^bb2
      %7 = "llvm.icmp"(%6, %0) <{predicate = 4 : i64}> : (i64, i64) -> i1
      "llvm.cond_br"(%7)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      "llvm.store"(%5, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %8 = "llvm.load"(%3) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %9 = "arith.addi"(%8, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %10 = "arith.subi"(%6, %1) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      "llvm.br"(%9, %10)[^bb1] : (i32, i64) -> ()
    ^bb3:  // pred: ^bb1
      "llvm.store"(%5, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ordered_region_accept_1 {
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
        accept ordered_region_cover_0 {
            input: r#"module {
  omp.private {type = private} @i_private_i32 : i32

  llvm.func @simd_ordered_linear() {
    %c0_i64 = llvm.mlir.constant(0 : i64) : i64
    %c1_i64 = llvm.mlir.constant(1 : i64) : i64
    %c1_i32 = llvm.mlir.constant(1 : i32) : i32
    %c10_i32 = llvm.mlir.constant(10 : i32) : i32
    %c10_val = llvm.mlir.constant(10 : i32) : i32
    %c2 = llvm.mlir.constant(2 : i32) : i32

    // Allocate arrays and loop variable
    %c100_i64 = llvm.mlir.constant(100 : i64) : i64
    %a = llvm.alloca %c100_i64 x i32 : (i64) -> !llvm.ptr
    %b = llvm.alloca %c100_i64 x i32 : (i64) -> !llvm.ptr
    %c = llvm.alloca %c100_i64 x i32 : (i64) -> !llvm.ptr
    %i = llvm.alloca %c1_i64 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr


    omp.simd linear(%i : !llvm.ptr = %c1_i32 : i32) private(@i_private_i32 %i -> %arg0 : !llvm.ptr) {
      omp.loop_nest (%iv) : i32 = (%c1_i32) to (%c10_i32) inclusive step (%c1_i32) {
        llvm.store %iv, %arg0 : i32, !llvm.ptr

        // Compute a[i] = b[i] * 10
        %i_val = llvm.load %arg0 : !llvm.ptr -> i32
        %i_idx = llvm.sext %i_val : i32 to i64
        %i_off = llvm.sub %i_idx, %c1_i64 : i64
        %b_ptr = llvm.getelementptr %b[%i_off] : (!llvm.ptr, i64) -> !llvm.ptr, i32
        %b_val = llvm.load %b_ptr : !llvm.ptr -> i32
        %a_val = llvm.mul %b_val, %c10_val : i32
        %a_ptr = llvm.getelementptr %a[%i_off] : (!llvm.ptr, i64) -> !llvm.ptr, i32
        llvm.store %a_val, %a_ptr : i32, !llvm.ptr

        // Ordered region
        omp.ordered.region par_level_simd {
          %i_ord = llvm.load %arg0 : !llvm.ptr -> i32
          %i_ord_idx = llvm.sext %i_ord : i32 to i64
          %i_ord_off = llvm.sub %i_ord_idx, %c1_i64 : i64
          %a_ord_ptr = llvm.getelementptr %a[%i_ord_off] : (!llvm.ptr, i64) -> !llvm.ptr, i32
          %a_ord_val = llvm.load %a_ord_ptr : !llvm.ptr -> i32
          omp.terminator
        }

        // Compute c[i] = a[i] * 2 (code after ordered region)
        %i_post = llvm.load %arg0 : !llvm.ptr -> i32
        %i_post_idx = llvm.sext %i_post : i32 to i64
        %i_post_off = llvm.sub %i_post_idx, %c1_i64 : i64
        %a_post_ptr = llvm.getelementptr %a[%i_post_off] : (!llvm.ptr, i64) -> !llvm.ptr, i32
        %a_post_val = llvm.load %a_post_ptr : !llvm.ptr -> i32
        %c_val = llvm.mul %a_post_val, %c2 : i32
        %c_ptr = llvm.getelementptr %c[%i_post_off] : (!llvm.ptr, i64) -> !llvm.ptr, i32
        llvm.store %c_val, %c_ptr : i32, !llvm.ptr

        omp.yield
      }
    } {linear_var_types = [i32]}
    llvm.return
  }
}
"#,
            custom: r#"module {
  omp.private {type = private} @i_private_i32 : i32
  llvm.func @simd_ordered_linear() {
    %0 = llvm.mlir.constant(0 : i64) : i64
    %1 = llvm.mlir.constant(1 : i64) : i64
    %2 = llvm.mlir.constant(1 : i32) : i32
    %3 = llvm.mlir.constant(10 : i32) : i32
    %4 = llvm.mlir.constant(10 : i32) : i32
    %5 = llvm.mlir.constant(2 : i32) : i32
    %6 = llvm.mlir.constant(100 : i64) : i64
    %7 = llvm.alloca %6 x i32 : (i64) -> !llvm.ptr
    %8 = llvm.alloca %6 x i32 : (i64) -> !llvm.ptr
    %9 = llvm.alloca %6 x i32 : (i64) -> !llvm.ptr
    %10 = llvm.alloca %1 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    omp.simd linear(%10 : !llvm.ptr = %2 : i32) private(@i_private_i32 %10 -> %arg0 : !llvm.ptr) {
      omp.loop_nest (%arg1) : i32 = (%2) to (%3) inclusive step (%2) {
        llvm.store %arg1, %arg0 : i32, !llvm.ptr
        %11 = llvm.load %arg0 : !llvm.ptr -> i32
        %12 = llvm.sext %11 : i32 to i64
        %13 = llvm.sub %12, %1 : i64
        %14 = llvm.getelementptr %8[%13] : (!llvm.ptr, i64) -> !llvm.ptr, i32
        %15 = llvm.load %14 : !llvm.ptr -> i32
        %16 = llvm.mul %15, %4 : i32
        %17 = llvm.getelementptr %7[%13] : (!llvm.ptr, i64) -> !llvm.ptr, i32
        llvm.store %16, %17 : i32, !llvm.ptr
        omp.ordered.region par_level_simd {
          %25 = llvm.load %arg0 : !llvm.ptr -> i32
          %26 = llvm.sext %25 : i32 to i64
          %27 = llvm.sub %26, %1 : i64
          %28 = llvm.getelementptr %7[%27] : (!llvm.ptr, i64) -> !llvm.ptr, i32
          %29 = llvm.load %28 : !llvm.ptr -> i32
          omp.terminator
        }
        %18 = llvm.load %arg0 : !llvm.ptr -> i32
        %19 = llvm.sext %18 : i32 to i64
        %20 = llvm.sub %19, %1 : i64
        %21 = llvm.getelementptr %7[%20] : (!llvm.ptr, i64) -> !llvm.ptr, i32
        %22 = llvm.load %21 : !llvm.ptr -> i32
        %23 = llvm.mul %22, %5 : i32
        %24 = llvm.getelementptr %9[%20] : (!llvm.ptr, i64) -> !llvm.ptr, i32
        llvm.store %23, %24 : i32, !llvm.ptr
        omp.yield
      }
    } {linear_var_types = [i32]}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "i_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "simd_ordered_linear", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
    %4 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
    %5 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    %6 = "llvm.mlir.constant"() <{value = 100 : i64}> : () -> i64
    %7 = "llvm.alloca"(%6) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %8 = "llvm.alloca"(%6) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %9 = "llvm.alloca"(%6) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %10 = "llvm.alloca"(%1) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    "omp.simd"(%10, %2, %10) <{linear_modifiers = [unit], linear_var_types = [i32], operandSegmentSizes = array<i32: 0, 0, 1, 1, 0, 1, 0>, private_syms = [@i_private_i32]}> ({
    ^bb0(%arg0: !llvm.ptr):
      "omp.loop_nest"(%2, %3, %2) <{loop_inclusive}> ({
      ^bb0(%arg1: i32):
        "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
        %11 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
        %12 = "llvm.sext"(%11) : (i32) -> i64
        %13 = "llvm.sub"(%12, %1) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
        %14 = "llvm.getelementptr"(%8, %13) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
        %15 = "llvm.load"(%14) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
        %16 = "llvm.mul"(%15, %4) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        %17 = "llvm.getelementptr"(%7, %13) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
        "llvm.store"(%16, %17) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
        "omp.ordered.region"() <{par_level_simd}> ({
          %25 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
          %26 = "llvm.sext"(%25) : (i32) -> i64
          %27 = "llvm.sub"(%26, %1) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
          %28 = "llvm.getelementptr"(%7, %27) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
          %29 = "llvm.load"(%28) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
          "omp.terminator"() : () -> ()
        }) : () -> ()
        %18 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
        %19 = "llvm.sext"(%18) : (i32) -> i64
        %20 = "llvm.sub"(%19, %1) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
        %21 = "llvm.getelementptr"(%7, %20) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
        %22 = "llvm.load"(%21) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
        %23 = "llvm.mul"(%22, %5) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        %24 = "llvm.getelementptr"(%9, %20) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
        "llvm.store"(%23, %24) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr, i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
