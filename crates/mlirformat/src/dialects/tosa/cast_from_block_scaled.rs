#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.cast_from_block_scaled`: Apply scales from a scale tensor to the values in a value tensor
///
/// Apply the scales from a scale tensor to the values in a value tensor, casting
/// the result to the output type. The block dimension must be the last dimension
/// of the tensor.
///
/// Note: This operation is deprecated. It will be removed in the future.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.cast_from_block_scaled", results(output_data), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), ods("block_size" = C::DialectCases("tosa.block_size", Pick::OneOf(&["BLOCK_SIZE_1", "BLOCK_SIZE_32"]))), kinds(operands = [K::Tensor, K::Tensor], results = [K::Tensor]))]
pub struct CastFromBlockScaledOp<'a> {
    #[slot(input_data_ty)]
    pub input_data: ValueId,
    #[slot(input_scale_ty)]
    pub input_scale: ValueId,
    #[attr(dialect = "tosa.block_size")]
    pub block_size: Attribute<'a>,
    pub input_data_ty: Type<'a>,
    pub input_scale_ty: Type<'a>,
    pub output_data: Type<'a>,
}
