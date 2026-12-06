use super::*;

#[mlir::op(
    "transform.gpu.map_nested_forall_to_threads",
    format = "$target `block_dims` `=` $block_dims (`sync_after_distribute` `=` $sync_after_distribute^)? (`warp_size` `=` $warp_size^)? attr-dict `:` functional-type($target, $result)",
    results(result),
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct MapNestedForallToThreads {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(dense = "i64", default = "array<i64>")]
    pub block_dims: Option<Attribute<'static>>,
    #[attr(default = "true")]
    pub sync_after_distribute: Option<Attribute<'static>>,
    #[attr(int = "i64", default = "32")]
    pub warp_size: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub result: Type<'static>,
}
