use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.func.replace_func_signature",
    format = "$function_name `args_interchange` `=` $args_interchange `results_interchange` `=` $results_interchange `at` $module attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(module), TransformHandleTypeInterface(transformed_module), TransformHandleTypeInterface(transformed_function), SymbolRefAttr(function_name), DenseI32ArrayAttr(args_interchange), DenseI32ArrayAttr(results_interchange))
)]
pub struct ReplaceFuncSignatureOp {
    pub module: ValueId,
    pub function_name: Attr,
    #[attr(dense = "i32")]
    pub args_interchange: Attr,
    #[attr(dense = "i32")]
    pub results_interchange: Attr,
    pub adjust_func_calls: bool,
    pub transformed_module: Ty,
    pub transformed_function: Ty,
}
