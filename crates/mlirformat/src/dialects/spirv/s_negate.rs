#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SNegate`: Signed-integer subtract of Operand from zero.
///
/// Result Type must be a scalar or vector of integer type.
///
/// Operand's type  must be a scalar or vector of integer type.  It must
/// have the same number of components as Result Type.  The component width
/// must equal the component width in Result Type.
///
///  Results are computed per component.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.SNegate %0 : i32
/// %3 = spirv.SNegate %2 : vector<4xi32>
/// ```
#[mlir::op("spirv.SNegate", format = "$operand attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, UsableInSpecConstantOp), effects())]
pub struct SNegateOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
