#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.call_opaque`: Opaque call operation
///
/// The `emitc.call_opaque` operation represents a C++ function call. The callee
/// can be an arbitrary non-empty string. The call allows specifying order
/// of operands and attributes in the call as follows:
///
/// - integer value of index type refers to an operand;
/// - attribute which will get lowered to constant value in call;
///
/// Example:
///
/// ```mlir
/// // Custom form defining a call to `foo()`.
/// %0 = emitc.call_opaque "foo" () : () -> i32
///
/// // Generic form of the same operation.
/// %0 = "emitc.call_opaque"() {callee = "foo"} : () -> i32
/// ```
#[mlir::op("emitc.call_opaque", format = "$callee `(` $arg_operands `)` prop-dict attr-dict `:` functional-type($arg_operands, $result)", results(result), ods("callee" = C::Str))]
pub struct CallOpaqueOp<'a> {
    #[slot(arg_operands_ty)]
    pub arg_operands: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub args: Option<Attribute<'a>>,
    pub template_args: Option<Attribute<'a>>,
    pub arg_operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}
