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
#[mlir::op("acc.reduction_accumulate", format = "$value `to` $memref $reductionOperator `:` type($value) `->` type($memref) attr-dict", effects(read(operand = 1), write(operand = 1)), ods("reductionOperator" = C::DialectCases("acc.reduction_operator", Pick::OneOf(&["none", "add", "mul", "max", "min", "iand", "ior", "xor", "eqv", "neqv", "land", "lor", "maximumf", "minimumf", "maxnumf", "minnumf"]))))]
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
