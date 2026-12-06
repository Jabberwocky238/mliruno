use super::*;

#[mlir::op(
    "transform.alternatives",
    format = "($scope^ `:` type($scope))? (`->` type($results)^)? attr-dict-with-keyword regions",
    results(results),
    traits(IsIsolatedFromAbove, PossibleTopLevelTransformOpTrait, SingleBlock)
)]
pub struct AlternativesOp {
    #[slot(scope_ty)]
    pub scope: Option<ValueId>,
    #[region]
    pub alternatives: Vec<RegionId>,
    pub scope_ty: Option<Type<'static>>,
    pub results: Vec<Type<'static>>,
}
