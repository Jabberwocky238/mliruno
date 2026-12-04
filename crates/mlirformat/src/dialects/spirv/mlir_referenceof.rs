#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.mlir.referenceof`: Reference a specialization constant.
///
/// Specialization constants in module scope are defined using symbol names.
/// This op generates an SSA value that can be used to refer to the symbol
/// within function scope for use in ops that expect an SSA value.
/// This operation has no corresponding SPIR-V instruction; it's merely used
/// for modelling purpose in the SPIR-V dialect. This op's return type is
/// the same as the specialization constant.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.mlir.referenceof @spec_const : f32
/// ```
///
/// TODO Add support for composite specialization constants.
#[mlir::op("spirv.mlir.referenceof", format = "$spec_const attr-dict `:` type($reference)", results(reference), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("spec_const" = C::FlatSymbolRef))]
pub struct ReferenceOfOp<'a> {
    pub spec_const: Attribute<'a>,
    pub reference: Type<'a>,
}
