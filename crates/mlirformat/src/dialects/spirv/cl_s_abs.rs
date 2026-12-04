#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.s_abs`: Absolute value of operand
///
/// Returns |x|, where x is treated as signed integer.
///
/// Result Type and x must be integer or vector(2,3,4,8,16) of
/// integer values.
///
/// All of the operands, including the Result Type operand,
/// must be of the same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.s_abs %0 : i32
/// %3 = spirv.CL.s_abs %1 : vector<3xi16>
/// ```
#[mlir::op("spirv.CL.s_abs", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct CLSAbsOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
