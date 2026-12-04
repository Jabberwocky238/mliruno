#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.FNegate`: Inverts the sign bit of Operand. (Note, however, that OpFNegate is still     considered a floating-point instruction, and so is subject to the     general floating-point rules regarding, for example, subnormals and NaN     propagation).
///
/// Result Type must be a scalar or vector of floating-point type.
///
/// The type of Operand must be the same as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.FNegate %0 : f32
/// %3 = spirv.FNegate %2 : vector<4xf32>
/// ```
#[mlir::op("spirv.FNegate", format = "$operand attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct FNegateOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
