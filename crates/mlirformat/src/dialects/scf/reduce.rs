#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `scf.reduce`: reduce operation for scf.parallel
///
/// The `scf.reduce` operation is the terminator for `scf.parallel` operations. It can model
/// an arbitrary number of reductions. It has one region per reduction. Each
/// region has one block with two arguments which have the same type as the
/// corresponding operand of `scf.reduce`. The operands of the op are the values
/// that should be reduce; one value per reduction.
///
/// The i-th reduction (i.e., the i-th region and the i-th operand) corresponds
/// the i-th initial value and the i-th result of the enclosing `scf.parallel`
/// op.
///
/// The `scf.reduce` operation contains regions whose entry blocks expect two
/// arguments of the same type as the corresponding operand. As the iteration
/// order of the enclosing parallel loop and hence reduction order is
/// unspecified, the results of the reductions may be non-deterministic unless
/// the reductions are associative and commutative.
///
/// The result of a reduction region (`scf.reduce.return` operand) must have the
/// same type as the corresponding `scf.reduce` operand and the corresponding
/// `scf.parallel` initial value.
///
/// Example:
///
/// ```mlir
/// %operand = arith.constant 1.0 : f32
/// scf.reduce(%operand : f32) {
///   ^bb0(%lhs : f32, %rhs: f32):
///     %res = arith.addf %lhs, %rhs : f32
///     scf.reduce.return %res : f32
/// }
/// ```
#[mlir::op(
    "scf.reduce",
    format = "(`(` $operands^ `:` type($operands) `)`)? $reductions attr-dict",
    traits(
        HasParent = [ParallelOp],
        HasRecursiveMemoryEffects,
        IsTerminator
    ),
    types("operands" = Tp::Not(&Tp::Token))
)]
pub struct ReduceOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub reductions: Vec<RegionId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduce_accept_0 {
            input: r#"func.func @no_hoist_parallel(
    %lb: index,
    %ub: index,
    %step: index) {
  scf.parallel (%i) = (%lb) to (%ub) step (%step) {
      %0 = memref.alloc() : memref<2xf32>
      scf.reduce
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_hoist_parallel(%arg0: index, %arg1: index, %arg2: index) {
    scf.parallel (%arg3) = (%arg0) to (%arg1) step (%arg2) {
      %alloc = memref.alloc() : memref<2xf32>
      scf.reduce 
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "no_hoist_parallel"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "scf.parallel"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg3: index):
      %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
      "scf.reduce"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduce_accept_1 {
            input: r#"func.func @par_dim_sequential() {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  scf.parallel (%iv) = (%c0) to (%c4) step (%c1) {
    scf.reduce
  } {acc.par_dims = #acc<par_dims[sequential]>}
  return
}
"#,
            custom: r#"module {
  func.func @par_dim_sequential() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    scf.parallel (%arg0) = (%c0) to (%c4) step (%c1) {
      scf.reduce 
    } {acc.par_dims = #acc<par_dims[sequential]>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "par_dim_sequential"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 4 : index}> : () -> index
    "scf.parallel"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg0: index):
      "scf.reduce"() : () -> ()
    }) {acc.par_dims = #acc<par_dims[sequential]>} : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduce_accept_2 {
            input: r#"func.func @par_dim_single_thread_x() {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c128 = arith.constant 128 : index
  scf.parallel (%iv) = (%c0) to (%c128) step (%c1) {
    scf.reduce
  } {acc.par_dims = #acc<par_dims[thread_x]>}
  return
}
"#,
            custom: r#"module {
  func.func @par_dim_single_thread_x() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c128 = arith.constant 128 : index
    scf.parallel (%arg0) = (%c0) to (%c128) step (%c1) {
      scf.reduce 
    } {acc.par_dims = #acc<par_dims[thread_x]>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "par_dim_single_thread_x"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 128 : index}> : () -> index
    "scf.parallel"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg0: index):
      "scf.reduce"() : () -> ()
    }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduce_cover_0 {
            input: r#"func.func @reduction1(%arg0 : index, %arg1 : index, %arg2 : index,
                 %arg3 : index, %arg4 : index) {
  %step = arith.constant 1 : index
  %zero = arith.constant 0.0 : f32
  scf.parallel (%i0, %i1) = (%arg0, %arg1) to (%arg2, %arg3)
                            step (%arg4, %step) init (%zero) -> (f32) {
    %one = arith.constant 1.0 : f32
    scf.reduce(%one : f32) {
    ^bb0(%lhs : f32, %rhs: f32):
      %res = arith.addf %lhs, %rhs : f32
      scf.reduce.return %res : f32
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @reduction1(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index) {
    %c1 = arith.constant 1 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = scf.parallel (%arg5, %arg6) = (%arg0, %arg1) to (%arg2, %arg3) step (%arg4, %c1) init (%cst) -> f32 {
      %cst_0 = arith.constant 1.000000e+00 : f32
      scf.reduce(%cst_0 : f32) {
      ^bb0(%arg7: f32, %arg8: f32):
        %1 = arith.addf %arg7, %arg8 : f32
        scf.reduce.return %1 : f32
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, index, index) -> (), sym_name = "reduction1"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "scf.parallel"(%arg0, %arg1, %arg2, %arg3, %arg4, %0, %1) <{operandSegmentSizes = array<i32: 2, 2, 2, 1>}> ({
    ^bb0(%arg5: index, %arg6: index):
      %3 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "scf.reduce"(%3) ({
      ^bb0(%arg7: f32, %arg8: f32):
        %4 = "arith.addf"(%arg7, %arg8) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "scf.reduce.return"(%4) : (f32) -> ()
      }) : (f32) -> ()
    }) : (index, index, index, index, index, index, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
