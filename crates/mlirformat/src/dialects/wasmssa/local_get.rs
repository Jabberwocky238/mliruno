#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.local_get`: Set local to value and return the operand.
///
/// Gets the value of a local variable and returns a reference to it.
///
/// Example:
///
/// ```mlir
/// // Retrieves a reference to `%a`, a float32 local
/// %b = wasmssa.local_get %a : ref to f32
/// ```
#[mlir::op("wasmssa.local_get", format = "$localVar `:` type($localVar) attr-dict", results(result))]
pub struct LocalGetOp<'a> {
    #[slot(local_var_ty, name = "localVar")]
    pub local_var: ValueId,
    #[dtype(strip = "wasmssa.local")]
    pub local_var_ty: Type<'a>,
    #[dtype(el = local_var_ty)]
    pub result: Type<'a>,
}
