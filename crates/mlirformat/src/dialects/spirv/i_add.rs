#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.IAdd`: Integer addition of Operand 1 and Operand 2.
///
/// Result Type must be a scalar or vector of integer type.
///
/// The type of Operand 1 and Operand 2  must be a scalar or vector of
/// integer type.  They must have the same number of components as Result
/// Type. They must have the same component width as Result Type.
///
/// The resulting value will equal the low-order N bits of the correct
/// result R, where N is the component width and R is computed with enough
/// precision to avoid overflow and underflow.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.IAdd %0, %1 : i32
/// %5 = spirv.IAdd %2, %3 : vector<4xi32>
///
/// ```
#[mlir::op("spirv.IAdd", format = "$operand1 `,` $operand2 attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, UsableInSpecConstantOp), effects())]
pub struct IAddOp<'a> {
    #[slot(result)]
    pub operand1: ValueId,
    #[slot(result)]
    pub operand2: ValueId,
    pub result: Type<'a>,
}
