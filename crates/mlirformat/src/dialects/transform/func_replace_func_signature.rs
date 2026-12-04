#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This transform takes a module and a function name, and replaces the
/// signature of the function by reordering the arguments and results
/// according to the interchange arrays. The function is expected to be
/// defined in the module, and the interchange arrays must match the number
/// of arguments and results of the function.
///
/// The `adjust_func_calls` attribute indicates whether the function calls
/// should be adjusted to match the new signature. If set to `true`, the
/// function calls will be adjusted to match the new signature, otherwise
/// they will not be adjusted.
///
/// This transform will emit a silenceable failure if:
///  - The function with the given name does not exist in the module.
///  - The interchange arrays do not match the number of arguments/results.
///  - The interchange arrays contain out of bound indices.
#[mlir::op("transform.func.replace_func_signature", format = "$function_name `args_interchange` `=` $args_interchange `results_interchange` `=` $results_interchange `at` $module attr-dict `:` functional-type($module, $transformed_module $transformed_function)", results(transformed_module, transformed_function))]
pub struct ReplaceFuncSignatureOp<'a> {
    #[slot(module_ty)]
    pub module: ValueId,
    pub function_name: Attribute<'a>,
    #[attr(dense = "i32")]
    pub args_interchange: Attribute<'a>,
    #[attr(dense = "i32")]
    pub results_interchange: Attribute<'a>,
    pub adjust_func_calls: bool,
    pub module_ty: Type<'a>,
    pub transformed_module: Type<'a>,
    pub transformed_function: Type<'a>,
}
