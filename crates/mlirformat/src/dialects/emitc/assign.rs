#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.assign`: Assign operation
///
/// The `emitc.assign` operation stores an SSA value to the location designated by an
/// EmitC variable. This operation doesn't return any value. The assigned value
/// must be of the same type as the variable being assigned. The operation is
/// emitted as a C/C++ '=' operator.
///
/// Example:
///
/// ```mlir
/// // Integer variable
/// %0 = "emitc.variable"(){value = 42 : i32} : () -> !emitc.lvalue<i32>
/// %1 = emitc.call_opaque "foo"() : () -> (i32)
///
/// // Assign emitted as `... = ...;`
/// "emitc.assign"(%0, %1) : (!emitc.lvalue<i32>, i32) -> ()
/// ```
#[mlir::op("emitc.assign", format = "$value `:` type($value) `to` $var `:` type($var) attr-dict", effects(write(operand = 0)))]
pub struct AssignOp<'a> {
    #[slot(var_ty)]
    pub var: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(strip = "emitc.lvalue")]
    pub var_ty: Type<'a>,
    pub value_ty: Type<'a>,
}
