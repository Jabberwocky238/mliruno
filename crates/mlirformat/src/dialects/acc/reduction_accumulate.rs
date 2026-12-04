#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.reduction_accumulate`: Accumulate an SSA value into a reduction variable
///
/// Accumulates a scalar SSA value into a pointer-like reduction variable.
///
/// Example:
/// ```mlir
/// %private = memref.alloca() {acc.par_dims = #acc<par_dims[thread_x]>} : memref<i32>
/// memref.store %c0, %private[] : memref<i32>
/// %partial = scf.parallel (%iv) = (%c0) to (%cN) step (%c1) init (%c0) -> i32 {
///   %v = memref.load %data[%iv] : memref<Nxi32>
///   scf.reduce(%v : i32) {
///   ^bb0(%lhs: i32, %rhs: i32):
///     %sum = arith.addi %lhs, %rhs : i32
///     scf.reduce.return %sum : i32
///   }
/// } {acc.par_dims = #acc<par_dims[thread_x]>}
/// acc.reduction_accumulate %partial to %private <add>
///     : i32 -> memref<i32> {par_dims = #acc<par_dims[thread_x]>}
/// acc.reduction_combine %private into %shared <add> : memref<i32>
///     {acc.par_dims = #acc<par_dims[thread_x]>}
/// ```
#[mlir::op(
    "acc.reduction_accumulate",
    format = "$value `to` $memref $reductionOperator `:` type($value) `->` type($memref) attr-dict",
    effects(
        read(operand = 1),
        write(operand = 1)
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
    )),
    types("value" = Tp::Or(&[
        Tp::Int(
            None,
            None
        ),
        Tp::AnyFloat,
        Tp::Complex
    ]))
)]
pub struct ReductionAccumulateOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[attr(name = "reductionOperator", dialect = "acc.reduction_operator")]
    pub reduction_operator: Attribute<'a>,
    #[attr(dialect = "acc.par_dims")]
    pub par_dims: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub memref_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduction_accumulate_accept_0 {
            input: r#"func.func @reduction_accumulate_thread_x(%partial: f32, %private: memref<f32>) {
  acc.reduction_accumulate %partial to %private <add>
      : f32 -> memref<f32> {par_dims = #acc<par_dims[thread_x]>}
  return
}
"#,
            custom: r#"module {
  func.func @reduction_accumulate_thread_x(%arg0: f32, %arg1: memref<f32>) {
    acc.reduction_accumulate %arg0 to %arg1 <add> : f32 -> memref<f32> {par_dims = #acc<par_dims[thread_x]>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<f32>) -> (), sym_name = "reduction_accumulate_thread_x"}> ({
  ^bb0(%arg0: f32, %arg1: memref<f32>):
    "acc.reduction_accumulate"(%arg0, %arg1) <{par_dims = #acc<par_dims[thread_x]>, reductionOperator = #acc.reduction_operator<add>}> : (f32, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_accumulate_accept_1 {
            input: r#"func.func @reduction_accumulate_block_thread(%partial: i32, %private: memref<i32>) {
  acc.reduction_accumulate %partial to %private <add>
      : i32 -> memref<i32> {par_dims = #acc<par_dims[block_x, thread_x]>}
  return
}
"#,
            custom: r#"module {
  func.func @reduction_accumulate_block_thread(%arg0: i32, %arg1: memref<i32>) {
    acc.reduction_accumulate %arg0 to %arg1 <add> : i32 -> memref<i32> {par_dims = #acc<par_dims[block_x, thread_x]>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<i32>) -> (), sym_name = "reduction_accumulate_block_thread"}> ({
  ^bb0(%arg0: i32, %arg1: memref<i32>):
    "acc.reduction_accumulate"(%arg0, %arg1) <{par_dims = #acc<par_dims[block_x, thread_x]>, reductionOperator = #acc.reduction_operator<add>}> : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_accumulate_accept_2 {
            input: r#"func.func @parallel_reduction_pattern(%data: memref<8xi32>, %shared: memref<i32>) {
  %c0 = arith.constant 0 : index
  %c8 = arith.constant 8 : index
  %c1 = arith.constant 1 : index
  %c0_i32 = arith.constant 0 : i32
  %private = memref.alloca() {acc.par_dims = #acc<par_dims[thread_x]>} : memref<i32>
  memref.store %c0_i32, %private[] : memref<i32>
  %partial = scf.parallel (%iv) = (%c0) to (%c8) step (%c1) init (%c0_i32) -> i32 {
    %v = memref.load %data[%iv] : memref<8xi32>
    scf.reduce(%v : i32) {
    ^bb0(%lhs: i32, %rhs: i32):
      %sum = arith.addi %lhs, %rhs : i32
      scf.reduce.return %sum : i32
    }
  } {acc.par_dims = #acc<par_dims[thread_x]>}
  acc.reduction_accumulate %partial to %private <add>
      : i32 -> memref<i32> {par_dims = #acc<par_dims[thread_x]>}
  acc.reduction_combine %private into %shared <add> : memref<i32>
      {acc.par_dims = #acc<par_dims[thread_x]>}
  return
}
"#,
            custom: r#"module {
  func.func @parallel_reduction_pattern(%arg0: memref<8xi32>, %arg1: memref<i32>) {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    %c0_i32 = arith.constant 0 : i32
    %alloca = memref.alloca() {acc.par_dims = #acc<par_dims[thread_x]>} : memref<i32>
    memref.store %c0_i32, %alloca[] : memref<i32>
    %0 = scf.parallel (%arg2) = (%c0) to (%c8) step (%c1) init (%c0_i32) -> i32 {
      %1 = memref.load %arg0[%arg2] : memref<8xi32>
      scf.reduce(%1 : i32) {
      ^bb0(%arg3: i32, %arg4: i32):
        %2 = arith.addi %arg3, %arg4 : i32
        scf.reduce.return %2 : i32
      }
    } {acc.par_dims = #acc<par_dims[thread_x]>}
    acc.reduction_accumulate %0 to %alloca <add> : i32 -> memref<i32> {par_dims = #acc<par_dims[thread_x]>}
    acc.reduction_combine %alloca into %arg1 <add> : memref<i32> {acc.par_dims = #acc<par_dims[thread_x]>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>, memref<i32>) -> (), sym_name = "parallel_reduction_pattern"}> ({
  ^bb0(%arg0: memref<8xi32>, %arg1: memref<i32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 8 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %4 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> {acc.par_dims = #acc<par_dims[thread_x]>} : () -> memref<i32>
    "memref.store"(%3, %4) : (i32, memref<i32>) -> ()
    %5 = "scf.parallel"(%0, %1, %2, %3) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>}> ({
    ^bb0(%arg2: index):
      %6 = "memref.load"(%arg0, %arg2) : (memref<8xi32>, index) -> i32
      "scf.reduce"(%6) ({
      ^bb0(%arg3: i32, %arg4: i32):
        %7 = "arith.addi"(%arg3, %arg4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        "scf.reduce.return"(%7) : (i32) -> ()
      }) : (i32) -> ()
    }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index, i32) -> i32
    "acc.reduction_accumulate"(%5, %4) <{par_dims = #acc<par_dims[thread_x]>, reductionOperator = #acc.reduction_operator<add>}> : (i32, memref<i32>) -> ()
    "acc.reduction_combine"(%arg1, %4) <{reductionOperator = #acc.reduction_operator<add>}> {acc.par_dims = #acc<par_dims[thread_x]>} : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify reduction_accumulate_reject_verify_3 {
            input: r#"func.func @reduction_accumulate_empty_par_dims() {
  %partial3 = arith.constant 4 : i32
  %private4 = memref.alloca() : memref<i32>
  acc.reduction_accumulate %partial3 to %private4 <add>
      : i32 -> memref<i32> {par_dims = #acc<par_dims[]>}
  return
}
"#,
            error: r#"'acc.reduction_accumulate' op par_dims must specify at least one parallel dimension"#,
        }
        reject_verify reduction_accumulate_reject_verify_4 {
            input: r#"func.func @reduction_accumulate_type_mismatch() {
  %wrong_ty = arith.constant 3.0 : f32
  %private_i32 = memref.alloca() : memref<i32>
  acc.reduction_accumulate %wrong_ty to %private_i32 <add>
      : f32 -> memref<i32> {par_dims = #acc<par_dims[thread_x]>}
  return
}
"#,
            error: r#"'acc.reduction_accumulate' op pointer-like element type must match value type"#,
        }
    }
}
