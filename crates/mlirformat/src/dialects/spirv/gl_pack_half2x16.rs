#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.PackHalf2x16`: Pack two-component vector of 32-bit floats into a 32-bit integer
///
/// Result is the unsigned integer obtained by converting the components of a
/// two-component floating-point vector to the 16-bit OpTypeFloat, and then packing
/// these two 16-bit integers into a 32-bit unsigned integer. The first vector
/// component specifies the 16 least-significant bits of the result; the second
/// component specifies the 16 most-significant bits.
///
/// The RelaxedPrecision Decoration only affects the conversion step of the instruction.
///
/// The v operand must be a vector of 2 components whose type is a 32-bit floating-point.
///
/// Result Type must be a 32-bit integer type.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.GL.PackHalf2x16 %0 : vector<2xf32> -> i32
/// ```
#[mlir::op("spirv.GL.PackHalf2x16", format = "attr-dict $operand `:` type($operand) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector], results = [K::Integer]))]
pub struct GLPackHalf2x16Op<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}
