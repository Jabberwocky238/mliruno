#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.member_call_opaque`: Opaque member call operation
///
/// The `emitc.member_call_opaque` operation represents a C++ member function
/// call. It takes a receiver operand, a callee string attribute (the method
/// name), and variadic operands for arguments.
///
/// The call allows specifying order of operands and attributes in the call as
/// follows:
/// - integer value of index type refers to an argument operand;
/// - attribute which will get lowered to constant value in call;
///
/// Example:
///
/// ```mlir
/// %0 = emitc.member_call_opaque %receiver "method" (%arg0, %arg1) : !emitc.opaque<"MyClass">, (i32, i32) -> i32
/// ```
#[mlir::op("emitc.member_call_opaque", format = "$receiver $callee `(` $arg_operands `)` prop-dict attr-dict `:` type($receiver) `,` functional-type($arg_operands, $result)", results(result), ods("callee" = C::Str))]
pub struct MemberCallOpaqueOp<'a> {
    #[slot(receiver_ty)]
    pub receiver: ValueId,
    #[slot(arg_operands_ty)]
    pub arg_operands: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub args: Option<Attribute<'a>>,
    pub template_args: Option<Attribute<'a>>,
    pub receiver_ty: Type<'a>,
    pub arg_operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}
