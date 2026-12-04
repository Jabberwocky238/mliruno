#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.UnpackHalf2x16`: Unpack 32-bit integer into two-component vector of 32-bit floats
///
/// Result is the two-component floating-point vector with components obtained by
/// unpacking a 32-bit unsigned integer into a pair of 16-bit values, interpreting
/// those values as 16-bit floating-point numbers according to the OpenGL
/// Specification, and converting them to 32-bit floating-point values. Subnormal
/// numbers are either preserved or flushed to zero, consistently within an
/// implementation.
///
/// The first component of the vector is obtained from the 16 least-significant bits
/// of v; the second component is obtained from the 16 most-significant bits of v.
///
/// The RelaxedPrecision Decoration only affects the conversion step of the instruction.
///
/// The v operand must be a scalar with 32-bit integer type.
///
/// Result Type must be a vector of 2 components whose type is 32-bit floating point.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.GL.UnpackHalf2x16 %0 : i32 -> vector<2xf32>
/// ```
#[mlir::op("spirv.GL.UnpackHalf2x16", format = "attr-dict $operand `:` type($operand) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Integer], results = [K::Vector]))]
pub struct GLUnpackHalf2x16Op<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
