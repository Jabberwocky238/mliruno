#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.reduction_accumulate_array`: Accumulates elements of an array
///
/// Accumulates elements of an array across the specified parallel dimension
/// given an acc.bounds op.
#[mlir::op("acc.reduction_accumulate_array", format = "$memref `bounds` `(` $bounds `)` $reductionOperator `:` type($memref) attr-dict", effects(read(operand = 0), write(operand = 0)), ods("reductionOperator" = C::DialectCases("acc.reduction_operator", Pick::OneOf(&["none", "add", "mul", "max", "min", "iand", "ior", "xor", "eqv", "neqv", "land", "lor", "maximumf", "minimumf", "maxnumf", "minnumf"]))))]
pub struct ReductionAccumulateArrayOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(bounds_ty)]
    pub bounds: ValueId,
    #[attr(name = "reductionOperator", dialect = "acc.reduction_operator")]
    pub reduction_operator: Attribute<'a>,
    #[attr(dialect = "acc.par_dims")]
    pub par_dims: Attribute<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub bounds_ty: Type<'a>,
}
