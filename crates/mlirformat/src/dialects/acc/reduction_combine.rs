#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.reduction_combine`: Combine a reduction partial sum with its original value
///
/// This operation is a composite to do a typical update of a reduction
/// variable. The intention of this operator is to facilitate codegen
/// decisions (such as generate an atomic update). E.g.
///
/// ```text
///   acc.reduction_combine %src into %dest <addi> : memref<i32>
/// ```
///
/// Might lower to something similar to
///
/// ```text
///   %loadSrc = memref.load %src[] : memref<i32>
///   %loadDest = memref.load %dest[] : memref<i32>
///   %combine = arith.addi %loadSrc, %loadDest : i32
///   memref.store %combine, %dest[] : memref<i32>
/// ```
///
/// The $destMemref operand is a "pointer" to the original reduction
/// variable (typically shared). The $srcMemref operand is a "pointer"
/// to the partial sum of the reduction (typically private).
///
/// The $kind is the OpenACC reduction operator that determines how to
/// accumulate the two values.
#[mlir::op(
    "acc.reduction_combine",
    format = "$srcMemref `into` $destMemref $reductionOperator `:` type($destMemref) attr-dict",
    traits(SameTypeOperands),
    effects(custom),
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
pub struct ReductionCombineOp<'a> {
    #[slot(dest_memref_ty, name = "destMemref")]
    pub dest_memref: ValueId,
    #[slot(dest_memref_ty, name = "srcMemref")]
    pub src_memref: ValueId,
    #[attr(name = "reductionOperator", dialect = "acc.reduction_operator")]
    pub reduction_operator: Attribute<'a>,
    pub dest_memref_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduction_combine_accept_0 {
            input: r#"func.func @test_acc_reduction_combine(%arg0 : memref<i32>, %arg1 : memref<i32>) {
  acc.reduction_combine %arg0 into %arg1 <add> : memref<i32>
  return
}
"#,
            custom: r#"module {
  func.func @test_acc_reduction_combine(%arg0: memref<i32>, %arg1: memref<i32>) {
    acc.reduction_combine %arg0 into %arg1 <add> : memref<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>) -> (), sym_name = "test_acc_reduction_combine"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    "acc.reduction_combine"(%arg1, %arg0) <{reductionOperator = #acc.reduction_operator<add>}> : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_combine_accept_1 {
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
    }
}
