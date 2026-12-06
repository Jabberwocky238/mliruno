use super::*;

#[mlir::op(
    "transform.func.deduplicate_func_args",
    format = "$function_name `at` $module attr-dict `:` functional-type(operands, results)",
    results(transformed_module, transformed_function)
)]
pub struct DeduplicateFuncArgsOp {
    #[slot(module_ty)]
    pub module: ValueId,
    pub function_name: Attribute<'static>,
    pub module_ty: Type<'static>,
    pub transformed_module: Type<'static>,
    pub transformed_function: Type<'static>,
}
