#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.NClamp`: Clamp x between min and max values, NaN-aware
///
/// Result is min(max(x, minVal), maxVal). The resulting value is poison if
/// minVal > maxVal. The semantics used by min() and max() are those of NMin
/// and NMax, so NaN arguments are considered missing.
///
/// The operands must all be a scalar or vector whose component type is
/// floating-point.
///
/// Result Type and the type of all operands must be the same type. Results are
/// computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.NClamp %x, %min, %max : f32
/// %3 = spirv.GL.NClamp %x, %min, %max : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.NClamp", format = "$x `,` $y `,` $z attr-dict `:` type($result)", results(result), effects())]
pub struct GLNClampOp<'a> {
    #[slot(result)]
    pub x: ValueId,
    #[slot(result)]
    pub y: ValueId,
    #[slot(result)]
    pub z: ValueId,
    pub result: Type<'a>,
}
