#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Tile`: Tile operator.
///
/// Replicates input1 multiples times along each dimension.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_tile
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_tile
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.Tile %input1, %multiples : !spirv.arm.tensor<10x28x21xi16>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<10x28x63xi16>
/// %1 = spirv.Tosa.Tile %input1, %multiples : !spirv.arm.tensor<31x19x5xf16>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<62x57x10xf16>
/// ```
///
/// For `%multiples = [1, 1, 3]`, the first two dimensions will be tiled once,
/// while the third will be tiled 3 times.
#[mlir::op("spirv.Tosa.Tile", format = "$input1 `,` $multiples attr-dict `:` qualified(type($input1)) `,` qualified(type($multiples)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaTileOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(multiples_ty)]
    pub multiples: ValueId,
    pub input1_ty: Type<'a>,
    pub multiples_ty: Type<'a>,
    pub output: Type<'a>,
}
