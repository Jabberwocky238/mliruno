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
#[mlir::op("acc.reduction_init", format = "$var $reductionOperator `:` type($result) $region attr-dict", results(result), traits(HasRecursiveMemoryEffects, SameOperandsAndResultType, SingleBlock, SingleBlockImplicitTerminator = YieldOp), ods("reductionOperator" = C::DialectCases("acc.reduction_operator", Pick::OneOf(&["none", "add", "mul", "max", "min", "iand", "ior", "xor", "eqv", "neqv", "land", "lor", "maximumf", "minimumf", "maxnumf", "minnumf"]))))]
pub struct ReductionInitOp<'a> {
    #[slot(result)]
    pub var: ValueId,
    #[attr(name = "reductionOperator", dialect = "acc.reduction_operator")]
    pub reduction_operator: Attribute<'a>,
    pub region: RegionId,
    pub result: Type<'a>,
}
