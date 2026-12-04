#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This transform takes a module and a function name, and deduplicates
/// the arguments of the function. The function is expected to be defined in
/// the module.
///
/// This transform will emit a silenceable failure if:
///  - The function with the given name does not exist in the module.
///  - The function does not have duplicate arguments.
///  - The function does not have a single call.
#[mlir::op("transform.func.deduplicate_func_args", format = "$function_name `at` $module attr-dict `:` functional-type($module, $transformed_module $transformed_function)", results(transformed_module, transformed_function))]
pub struct DeduplicateFuncArgsOp<'a> {
    #[slot(module_ty)]
    pub module: ValueId,
    pub function_name: Attribute<'a>,
    pub module_ty: Type<'a>,
    pub transformed_module: Type<'a>,
    pub transformed_function: Type<'a>,
}
