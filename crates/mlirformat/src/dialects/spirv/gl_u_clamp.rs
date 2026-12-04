#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.UClamp`: Clamp x between min and max values.
///
/// Result is min(max(x, minVal), maxVal), where x, minVal and maxVal are
/// interpreted as unsigned integers. The resulting value is poison if
/// minVal > maxVal.
///
/// Result Type and the type of the operands must both be integer scalar or
/// integer vector types. Result Type and operand types must have the same number
/// of components with the same component width. Results are computed per
/// component.
///
/// <!-- End of AutoGen section -->
/// ```text
/// uclamp-op ::= ssa-id `=` `spirv.GL.UClamp` ssa-use, ssa-use, ssa-use `:`
///            unsigned-signless-scalar-vector-type
/// ```
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.UClamp %x, %min, %max : i32
/// %3 = spirv.GL.UClamp %x, %min, %max : vector<3xui16>
/// ```
#[mlir::op("spirv.GL.UClamp", format = "$x `,` $y `,` $z attr-dict `:` type($result)", results(result), effects())]
pub struct GLUClampOp<'a> {
    #[slot(result)]
    pub x: ValueId,
    #[slot(result)]
    pub y: ValueId,
    #[slot(result)]
    pub z: ValueId,
    pub result: Type<'a>,
}
