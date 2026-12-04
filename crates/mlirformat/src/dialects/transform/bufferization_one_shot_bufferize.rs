#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that the given `target` op should be bufferized with One-Shot
/// Bufferize. The bufferization can be configured with various attributes that
/// corresponding to options in `BufferizationOptions` and the
/// `one-shot-bufferize` pass. More information can be found in the pass
/// documentation.
///
/// The targeted ops must be modules or functions. This is because there is
/// always a single, bufferized replacement op for such targets.
///
/// Note: Only ops that implement `BufferizableOpInterface` are bufferized. All
/// other ops are ignored if `allow_unknown_ops`. If `allow_unknown_ops` is
/// unset, this transform fails when an unknown/non-bufferizable op is found.
/// Many ops implement `BufferizableOpInterface` via an external model. These
/// external models must be registered when applying this transform op;
/// otherwise, said ops would be considered non-bufferizable.
///
/// #### Return modes
///
/// This operation consumes the `target` handle and produces the `transformed`
/// handle.
#[mlir::op("transform.bufferization.one_shot_bufferize", format = "(`layout` `{` $function_boundary_type_conversion^ `}`)? $target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct OneShotBufferizeOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i32")]
    pub function_boundary_type_conversion: Option<LayoutMapOption>,
    #[attr(default = "false")]
    pub allow_return_allocs_from_loops: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub allow_unknown_ops: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub bufferize_function_boundaries: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub dump_alias_sets: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub test_analysis_only: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub print_conflicts: Option<Attribute<'a>>,
    #[attr(default = "true")]
    pub check_parallel_regions: Option<Attribute<'a>>,
    #[attr(default = "\"memref.copy\"")]
    pub memcpy_op: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
