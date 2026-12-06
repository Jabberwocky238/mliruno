use super::*;

#[mlir::op(
    "transform.bufferization.one_shot_bufferize",
    format = "(`layout` `{` $function_boundary_type_conversion^ `}`)? $target attr-dict `:` functional-type($target, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait)
)]
pub struct OneShotBufferizeOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i32")]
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
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
