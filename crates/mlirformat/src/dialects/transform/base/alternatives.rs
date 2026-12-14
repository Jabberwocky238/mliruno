use super::*;

#[mlir::op(
    "transform.alternatives",
    terminator = "transform.yield",
    format = "($scope^ `:` type($scope))? (`->` type($results)^)? attr-dict-with-keyword regions",
    traits(TransformOpInterface, IsIsolatedFromAbove, PossibleTopLevelTransformOpTrait, SingleBlock)
)]
pub struct AlternativesOp {
    pub scope: Option<ValueId>,
    pub alternatives: Vec<RegionId>,
    pub results: Vec<Type<'static>>,
}
