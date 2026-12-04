#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Not`: Complement the bits of Operand.
///
/// Results are computed per component, and within each component, per bit.
///
/// Result Type must be a scalar or vector of integer type.
///
/// Operand's type  must be a scalar or vector of integer type.  It must
/// have the same number of components as Result Type.  The component width
/// must equal the component width in Result Type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.Not %0 : i32
/// %3 = spirv.Not %1 : vector<4xi32>
/// ```
#[mlir::op("spirv.Not", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType, UsableInSpecConstantOp), effects())]
pub struct NotOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
