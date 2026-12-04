#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.local_tee`: Set local to value and return the operand.
///
/// Sets the value of a local variable and returns it.
///
/// Example:
///
/// ```mlir
/// // Sets `%b`, to the value of `%c` and returns it in %a
///  %a = wasmssa.local_tee %b :  ref to i32 to %c : i32
/// ```
#[mlir::op("wasmssa.local_tee", format = "$localVar `:` type($localVar) `to` $value `:` type($value) attr-dict", results(result))]
pub struct LocalTeeOp<'a> {
    #[slot(local_var_ty, name = "localVar")]
    pub local_var: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(strip = "wasmssa.local")]
    pub local_var_ty: Type<'a>,
    pub value_ty: Type<'a>,
    #[dtype(el = local_var_ty)]
    pub result: Type<'a>,
}
