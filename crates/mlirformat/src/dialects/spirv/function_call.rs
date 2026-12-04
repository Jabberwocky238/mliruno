#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.FunctionCall`: Call a function.
///
/// Result Type is the type of the return value of the function. It must be
/// the same as the Return Type operand of the Function Type operand of the
/// Function operand.
///
/// Function is an OpFunction instruction.  This could be a forward
/// reference.
///
/// Argument N is the object to copy to parameter N of Function.
///
/// Note: A forward call is possible because there is no missing type
/// information: Result Type must match the Return Type of the function, and
/// the calling argument types must match the formal parameter types.
///
/// #### Example:
///
/// ```mlir
/// spirv.FunctionCall @f_void(%arg0) : (i32) ->  ()
/// %0 = spirv.FunctionCall @f_iadd(%arg0, %arg1) : (i32, i32) -> i32
/// ```
#[mlir::op("spirv.FunctionCall", format = "$callee `(` $arguments `)` attr-dict `:` functional-type($arguments, $return_value)", results(return_value), ods("callee" = C::FlatSymbolRef))]
pub struct FunctionCallOp<'a> {
    #[slot(arguments_ty)]
    pub arguments: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub arguments_ty: Vec<Type<'a>>,
    pub return_value: Vec<Type<'a>>,
}
