use super::*;

#[mlir::op(
    "transform.func.deduplicate_func_args",
    format = "$function_name `at` $module attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(module), TransformHandleTypeInterface(transformed_module), TransformHandleTypeInterface(transformed_function), AnyAttrOf<(SymbolRefAttr,)>(function_name))
)]
pub struct DeduplicateFuncArgsOp {
    pub module: ValueId,
    pub function_name: Attribute<'static>,
    pub transformed_module: Type<'static>,
    pub transformed_function: Type<'static>,
}
