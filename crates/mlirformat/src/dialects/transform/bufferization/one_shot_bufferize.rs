use super::*;

#[mlir::op(
    "transform.bufferization.one_shot_bufferize",
    format = "(`layout` `{` $function_boundary_type_conversion^ `}`)? $target attr-dict `:` functional-type($target, results)",
    traits(FunctionalStyleTransformOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed), OneShotBufferize(memcpy_op, print_conflicts, dump_alias_sets, test_analysis_only))
)]
pub struct OneShotBufferizeOp {
    pub target: ValueId,
    pub function_boundary_type_conversion: Option<LayoutMapOption>,
    #[attr(default = "false")]
    pub allow_return_allocs_from_loops: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub allow_unknown_ops: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub bufferize_function_boundaries: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub dump_alias_sets: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub test_analysis_only: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub print_conflicts: Option<Attribute<'static>>,
    #[attr(default = "true")]
    pub check_parallel_regions: Option<Attribute<'static>>,
    #[attr(default = r#""memref.copy""#)]
    pub memcpy_op: Option<Attribute<'static>>,
    pub transformed: Type<'static>,
}
