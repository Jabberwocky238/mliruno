use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.func.deduplicate_func_args",
    format = "$function_name `at` $module attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(module), TransformHandleTypeInterface(transformed_module), TransformHandleTypeInterface(transformed_function), SymbolRefAttr(function_name))
)]
pub struct DeduplicateFuncArgsOp {
    pub module: ValueId,
    pub function_name: Attr,
    pub transformed_module: Ty,
    pub transformed_function: Ty,
}
