use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.bufferization.one_shot_bufferize",
    format = "(`layout` `{` $function_boundary_type_conversion^ `}`)? $target attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed), OneShotBufferize(memcpy_op, print_conflicts, dump_alias_sets, test_analysis_only), BoolAttr(allow_return_allocs_from_loops), BoolAttr(allow_unknown_ops), BoolAttr(bufferize_function_boundaries), BoolAttr(dump_alias_sets), BoolAttr(test_analysis_only), BoolAttr(print_conflicts), BoolAttr(check_parallel_regions), StrAttr(memcpy_op))
)]
pub struct OneShotBufferizeOp {
    pub target: ValueId,
    pub function_boundary_type_conversion: Option<LayoutMapOption>,
    #[attr(default = "false")]
    pub allow_return_allocs_from_loops: Option<Attr>,
    #[attr(default = "false")]
    pub allow_unknown_ops: Option<Attr>,
    #[attr(default = "false")]
    pub bufferize_function_boundaries: Option<Attr>,
    #[attr(default = "false")]
    pub dump_alias_sets: Option<Attr>,
    #[attr(default = "false")]
    pub test_analysis_only: Option<Attr>,
    #[attr(default = "false")]
    pub print_conflicts: Option<Attr>,
    #[attr(default = "true")]
    pub check_parallel_regions: Option<Attr>,
    #[attr(default = r#""memref.copy""#)]
    pub memcpy_op: Option<Attr>,
    pub transformed: Ty,
}
