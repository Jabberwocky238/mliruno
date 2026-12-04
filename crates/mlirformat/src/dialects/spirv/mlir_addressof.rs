#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.mlir.addressof`: Get the address of a global variable.
///
/// Variables in module scope are defined using symbol names. This op generates
/// an SSA value that can be used to refer to the symbol within function scope
/// for use in ops that expect an SSA value. This operation has no corresponding
/// SPIR-V instruction; it's merely used for modelling purpose in the SPIR-V
/// dialect. Since variables in module scope in SPIR-V dialect are of pointer
/// type, this op returns a pointer type as well, and the type is the same as
/// the variable referenced.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.mlir.addressof @global_var : !spirv.ptr<f32, Input>
/// ```
#[mlir::op("spirv.mlir.addressof", format = "$variable attr-dict `:` type($pointer)", results(pointer), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("variable" = C::FlatSymbolRef))]
pub struct AddressOfOp<'a> {
    pub variable: Attribute<'a>,
    pub pointer: Type<'a>,
}
