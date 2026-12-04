#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.local_set`: Set local to given value
///
/// Sets the value of a local variable.
///
/// Example:
///
/// ```mlir
/// // Sets `%d`, to the value of `%c`
/// wasmssa.local_set %d :  ref to i32 to %c : i32
/// ```
#[mlir::op("wasmssa.local_set", format = "$localVar `:` type($localVar) `to` $value `:` type($value) attr-dict")]
pub struct LocalSetOp<'a> {
    #[slot(local_var_ty, name = "localVar")]
    pub local_var: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(strip = "wasmssa.local")]
    pub local_var_ty: Type<'a>,
    pub value_ty: Type<'a>,
}
