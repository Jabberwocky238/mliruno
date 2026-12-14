use super::*;

#[mlir::op(
    "transform.gpu.map_nested_forall_to_threads",
    format = "$target `block_dims` `=` $block_dims (`sync_after_distribute` `=` $sync_after_distribute^)? (`warp_size` `=` $warp_size^)? attr-dict `:` functional-type($target, $result)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(result), DenseI64ArrayAttr(block_dims), BoolAttr(sync_after_distribute), I64Attr(warp_size))
)]
pub struct MapNestedForallToThreads {
    pub target: ValueId,
    #[attr(dense = "i64", default = "array<i64>")]
    pub block_dims: Option<Attribute<'static>>,
    #[attr(default = "true")]
    pub sync_after_distribute: Option<Attribute<'static>>,
    #[attr(int = "i64", default = "32")]
    pub warp_size: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
