use super::*;

#[mlir::op(
    "transform.gpu.map_forall_to_blocks",
    format = "$target (`generate_gpu_launch` $generate_gpu_launch^)? (`grid_dims` `=` $grid_dims^)? attr-dict `:` functional-type($target, $result)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(result), GridDims(grid_dims), DenseI64ArrayAttr(grid_dims))
)]
pub struct MapForallToBlocks {
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub grid_dims: Option<Attribute<'static>>,
    pub generate_gpu_launch: bool,
    pub result: Type<'static>,
}
