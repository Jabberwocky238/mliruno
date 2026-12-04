#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.fmax`: Return maximum of two floating-point operands
///
/// Returns y if x < y, otherwise it returns x. If one argument is a NaN,
/// Fmax returns the other argument. If both arguments are NaNs, Fmax returns a NaN.
///
/// Result Type, x and y must be floating-point or vector(2,3,4,8,16)
/// of floating-point values.
///
/// All of the operands, including the Result Type operand,
/// must be of the same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.fmax %0, %1 : f32
/// %3 = spirv.CL.fmax %0, %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.CL.fmax", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct CLFMaxOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
