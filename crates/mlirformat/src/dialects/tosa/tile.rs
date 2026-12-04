#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.tile`: Tile operator.
///
/// Replicates input1 multiples times along each dimension.
#[mlir::op("tosa.tile", format = "$input1 `,` $multiples attr-dict `:` functional-type($input1 $multiples, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Any], results = [K::Tensor]))]
pub struct TileOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(multiples_ty)]
    pub multiples: ValueId,
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub multiples_ty: Type<'a>,
    pub output: Type<'a>,
}
