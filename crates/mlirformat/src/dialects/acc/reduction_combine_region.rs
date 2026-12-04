#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.reduction_combine_region`: Combine a reduction private value with its original (recipe)
///
/// This operation provides materialized reduction combine code from an
/// OpenACC reduction recipe. The region takes the partially reduced value(s)
/// from the private reduction variable and combines them with the current
/// value(s) in the original/shared reduction variable. The region is
/// terminated by `acc.yield` with no operands.
///
/// The destVar operand is the original/shared reduction variable.
/// The srcVar operand is typically the result of acc.reduction_init.
#[mlir::op("acc.reduction_combine_region", format = "$srcVar `into` $destVar `:` type($srcVar) $region attr-dict", traits(HasRecursiveMemoryEffects, SameTypeOperands, SingleBlock, SingleBlockImplicitTerminator = YieldOp))]
pub struct ReductionCombineRegionOp<'a> {
    #[slot(dest_var_ty, name = "destVar")]
    pub dest_var: ValueId,
    #[slot(dest_var_ty, name = "srcVar")]
    pub src_var: ValueId,
    pub region: RegionId,
    pub dest_var_ty: Type<'a>,
}
