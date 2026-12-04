#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.reduction_init`: Allocate and initialize a reduction variable from a recipe
///
/// This operation provides materialized allocation and initialization for a
/// private reduction variable from an OpenACC reduction recipe. The region
/// contains the recipe's init code and must yield a single value (the private
/// reduction storage) via `acc.yield`.
///
/// The var operand is the original/shared reduction variable. The
/// reduction_operator specifies the reduction kind (e.g. add, mul).
#[mlir::op(
    "acc.reduction_init",
    format = "$var $reductionOperator `:` type($result) $region attr-dict",
    results(result),
    traits(
        HasRecursiveMemoryEffects,
        SameOperandsAndResultType,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    ),
    ods("reductionOperator" = C::DialectCases(
        "acc.reduction_operator",
        Pick::OneOf(&[
            "none",
            "add",
            "mul",
            "max",
            "min",
            "iand",
            "ior",
            "xor",
            "eqv",
            "neqv",
            "land",
            "lor",
            "maximumf",
            "minimumf",
            "maxnumf",
            "minnumf"
        ])
    ))
)]
pub struct ReductionInitOp<'a> {
    #[slot(result)]
    pub var: ValueId,
    #[attr(name = "reductionOperator", dialect = "acc.reduction_operator")]
    pub reduction_operator: Attribute<'a>,
    pub region: RegionId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduction_init_upstream {
            input: r#"func.func @compute_region_two_dims(%data: memref<8xi32>,
                                   %reduction_var: memref<i32>) {
  %c8 = arith.constant 8 : index
  %c128 = arith.constant 128 : index
  %copyin_data = acc.copyin varPtr(%data : memref<8xi32>) -> memref<8xi32>
  %copyin_red = acc.copyin varPtr(%reduction_var : memref<i32>) -> memref<i32> {dataClause = #acc<data_clause acc_reduction>}
  acc.kernel_environment dataOperands(%copyin_data, %copyin_red : memref<8xi32>, memref<i32>) {
    %w0 = acc.par_width %c8 {par_dim = #acc.par_dim<block_x>}
    %w1 = acc.par_width %c128 {par_dim = #acc.par_dim<thread_x>}
    acc.compute_region launch(%arg0 = %w0, %arg1 = %w1)
        ins(%arg2 = %copyin_data, %arg3 = %copyin_red) : (memref<8xi32>, memref<i32>) {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %c8_inner = arith.constant 8 : index
      %c0_i32 = arith.constant 0 : i32
      %init = acc.reduction_init %arg3 <add> : memref<i32> {
        %alloca = memref.alloca() : memref<i32>
        memref.store %c0_i32, %alloca[] : memref<i32>
        acc.yield %alloca : memref<i32>
      }
      scf.parallel (%iv) = (%c0) to (%c8_inner) step (%c1) {
        %v = memref.load %arg2[%iv] : memref<8xi32>
        %cur = memref.load %init[] : memref<i32>
        %sum = arith.addi %cur, %v : i32
        memref.store %sum, %init[] : memref<i32>
        scf.reduce
      } {acc.par_dims = #acc<par_dims[block_x, thread_x]>}
      acc.reduction_combine %init into %arg3 <add> : memref<i32>
      acc.yield
    } {origin = "acc.parallel"}
  }
  acc.copyout accPtr(%copyin_red : memref<i32>) to varPtr(%reduction_var : memref<i32>) {dataClause = #acc<data_clause acc_reduction>}
  acc.delete accPtr(%copyin_data : memref<8xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @compute_region_two_dims(%arg0: memref<8xi32>, %arg1: memref<i32>) {
    %c8 = arith.constant 8 : index
    %c128 = arith.constant 128 : index
    %0 = acc.copyin varPtr(%arg0 : memref<8xi32>) -> memref<8xi32>
    %1 = acc.copyin varPtr(%arg1 : memref<i32>) -> memref<i32> {dataClause = #acc<data_clause acc_reduction>}
    acc.kernel_environment dataOperands(%0, %1 : memref<8xi32>, memref<i32>) {
      %2 = acc.par_width %c8 {par_dim = #acc.par_dim<block_x>}
      %3 = acc.par_width %c128 {par_dim = #acc.par_dim<thread_x>}
      acc.compute_region launch(%arg2 = %2, %arg3 = %3) ins(%arg4 = %0, %arg5 = %1) : (memref<8xi32>, memref<i32>) {
        %c0 = arith.constant 0 : index
        %c1 = arith.constant 1 : index
        %c8_0 = arith.constant 8 : index
        %c0_i32 = arith.constant 0 : i32
        %4 = acc.reduction_init %arg5 <add> : memref<i32> {
          %alloca = memref.alloca() : memref<i32>
          memref.store %c0_i32, %alloca[] : memref<i32>
          acc.yield %alloca : memref<i32>
        }
        scf.parallel (%arg6) = (%c0) to (%c8_0) step (%c1) {
          %5 = memref.load %arg4[%arg6] : memref<8xi32>
          %6 = memref.load %4[] : memref<i32>
          %7 = arith.addi %6, %5 : i32
          memref.store %7, %4[] : memref<i32>
          scf.reduce 
        } {acc.par_dims = #acc<par_dims[block_x, thread_x]>}
        acc.reduction_combine %4 into %arg5 <add> : memref<i32>
        acc.yield
      } {origin = "acc.parallel"}
    }
    acc.copyout accPtr(%1 : memref<i32>) to varPtr(%arg1 : memref<i32>) {dataClause = #acc<data_clause acc_reduction>}
    acc.delete accPtr(%0 : memref<8xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>, memref<i32>) -> (), sym_name = "compute_region_two_dims"}> ({
  ^bb0(%arg0: memref<8xi32>, %arg1: memref<i32>):
    %0 = "arith.constant"() <{value = 8 : index}> : () -> index
    %1 = "arith.constant"() <{value = 128 : index}> : () -> index
    %2 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<8xi32>) -> memref<8xi32>
    %3 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.kernel_environment"(%2, %3) <{operandSegmentSizes = array<i32: 2, 0, 0, 0>}> ({
      %4 = "acc.par_width"(%0) <{par_dim = #acc.par_dim<block_x>}> : (index) -> index
      %5 = "acc.par_width"(%1) <{par_dim = #acc.par_dim<thread_x>}> : (index) -> index
      "acc.compute_region"(%4, %5, %2, %3) <{operandSegmentSizes = array<i32: 2, 2, 0>, origin = "acc.parallel"}> ({
      ^bb0(%arg2: index, %arg3: index, %arg4: memref<8xi32>, %arg5: memref<i32>):
        %6 = "arith.constant"() <{value = 0 : index}> : () -> index
        %7 = "arith.constant"() <{value = 1 : index}> : () -> index
        %8 = "arith.constant"() <{value = 8 : index}> : () -> index
        %9 = "arith.constant"() <{value = 0 : i32}> : () -> i32
        %10 = "acc.reduction_init"(%arg5) <{reductionOperator = #acc.reduction_operator<add>}> ({
          %14 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
          "memref.store"(%9, %14) : (i32, memref<i32>) -> ()
          "acc.yield"(%14) : (memref<i32>) -> ()
        }) : (memref<i32>) -> memref<i32>
        "scf.parallel"(%6, %8, %7) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        ^bb0(%arg6: index):
          %11 = "memref.load"(%arg4, %arg6) : (memref<8xi32>, index) -> i32
          %12 = "memref.load"(%10) : (memref<i32>) -> i32
          %13 = "arith.addi"(%12, %11) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
          "memref.store"(%13, %10) : (i32, memref<i32>) -> ()
          "scf.reduce"() : () -> ()
        }) {acc.par_dims = #acc<par_dims[block_x, thread_x]>} : (index, index, index) -> ()
        "acc.reduction_combine"(%arg5, %10) <{reductionOperator = #acc.reduction_operator<add>}> : (memref<i32>, memref<i32>) -> ()
        "acc.yield"() : () -> ()
      }) : (index, index, memref<8xi32>, memref<i32>) -> ()
    }) : (memref<8xi32>, memref<i32>) -> ()
    "acc.copyout"(%3, %arg1) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<i32>, memref<i32>) -> ()
    "acc.delete"(%2) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<8xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
