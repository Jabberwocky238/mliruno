#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.PackSnorm4x8`: Pack four-component vector of normalized 32-bit floats into a 32-bit integer
///
/// First, converts each component of the normalized floating-point value v into
/// 8-bit integer values. These are then packed into the result.
///
/// The conversion for component c of v to fixed point is done as follows:
///
/// ```text
/// round(clamp(c, -1, +1) * 127.0)
/// ```
///
/// The RelaxedPrecision Decoration only affects the conversion step of the instruction.
///
/// The first component of the vector is written to the least significant bits of the
/// output; the last component is written to the most significant bits.
///
/// The v operand must be a vector of 4 components whose type is a 32-bit floating-point.
///
/// Result Type must be a 32-bit integer type.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GL.PackSnorm4x8 %1 : vector<4xf32> -> i32
/// ```
#[mlir::op("spirv.GL.PackSnorm4x8", format = "attr-dict $operand `:` type($operand) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector], results = [K::Integer]))]
pub struct GLPackSnorm4x8Op<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}
