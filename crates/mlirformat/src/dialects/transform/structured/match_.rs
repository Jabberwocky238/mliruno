use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.structured.match",
    format = "(`ops` `{` $ops^ `}`)? (`interface` `{` $interface^ `}`)? (`attributes` $op_attrs^)? (`filter_result_type` `=` $filter_result_type^)? (`filter_operand_types` `=` $filter_operand_types^)? `in` $target attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(results))
)]
pub struct MatchOp {
    pub target: ValueId,
    pub ops: Option<Attr>,
    pub interface: Option<MatchInterfaceEnum>,
    pub op_attrs: Option<Attr>,
    pub filter_result_type: Option<Attr>,
    pub filter_operand_types: Option<Attr>,
    pub results: Ty,
}
