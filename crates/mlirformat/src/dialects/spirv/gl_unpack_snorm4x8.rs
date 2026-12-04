#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.UnpackSnorm4x8`: Unpack 32-bit integer into four-component vector of normalized 32-bit floats
///
/// First, unpacks a single 32-bit unsigned integer p into four 8-bit signed integers.
/// Then, each component is converted to a normalized floating-point value to generate
/// the result. The conversion for unpacked fixed-point value f to floating point is
/// done as follows:
///
/// ```text
/// clamp(f / 127.0, -1, +1)
/// ```
///
/// The first component of the result is extracted from the least significant bits of the
/// input; the last component is extracted from the most significant bits.
///
/// The RelaxedPrecision Decoration only affects the conversion step of the instruction.
///
/// The p operand must be a scalar with 32-bit integer type.
///
/// Result Type must be a vector of 4 components whose type is 32-bit floating point.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GL.UnpackSnorm4x8 %1 : i32 -> vector<4xf32>
/// ```
#[mlir::op("spirv.GL.UnpackSnorm4x8", format = "attr-dict $operand `:` type($operand) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Integer], results = [K::Vector]))]
pub struct GLUnpackSnorm4x8Op<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
