#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.FMix`: Builds the linear blend of x and y
///
/// Result is the linear blend of x and y, i.e., x * (1 - a) + y * a.
///
/// The operands must all be a scalar or vector whose component type is floating-point.
///
/// Result Type and the type of all operands must be the same type. Results are computed per component.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GL.FMix %x : f32, %y : f32, %a : f32 -> f32
/// %0 = spirv.GL.FMix %x : vector<4xf32>, %y : vector<4xf32>, %a : vector<4xf32> -> vector<4xf32>
/// ```
#[mlir::op("spirv.GL.FMix", format = "attr-dict $x `:` type($x) `,` $y `:` type($y) `,` $a `:` type($a) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GLFMixOp<'a> {
    #[slot(result)]
    pub x: ValueId,
    #[slot(result)]
    pub y: ValueId,
    #[slot(result)]
    pub a: ValueId,
    pub result: Type<'a>,
}
