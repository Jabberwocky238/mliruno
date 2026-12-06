use super::*;

#[mlir::op(
    "transform.gpu.map_forall_to_blocks",
    format = "$target (`generate_gpu_launch` $generate_gpu_launch^)? (`grid_dims` `=` $grid_dims^)? attr-dict `:` functional-type($target, $result)",
    results(result),
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct MapForallToBlocks {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub grid_dims: Option<Attribute<'static>>,
    #[attr]
    pub generate_gpu_launch: bool,
    pub target_ty: Type<'static>,
    pub result: Type<'static>,
}
