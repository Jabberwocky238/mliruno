#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.call`: Call operation
///
/// The `emitc.call` operation represents a direct call to an `emitc.func`
/// that is within the same symbol scope as the call. The operands and result type
/// of the call must match the specified function type. The callee is encoded as a
/// symbol reference attribute named "callee".
///
/// Example:
///
/// ```mlir
/// %2 = emitc.call @my_add(%0, %1) : (f32, f32) -> f32
/// ```
#[mlir::op("emitc.call", format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, $result)", results(result), ods("callee" = C::FlatSymbolRef))]
pub struct CallOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}
