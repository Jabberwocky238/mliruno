#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.cast_to_block_scaled`: Calculate scale tensor values per block, output to separate scale and data tensors.
///
/// Calculate a scale value per block of input values and use that to calculate
/// scaled data values from an input tensor. The output tensors are cast to the
/// specified scale and value types. The block dimension will be the last dimension
/// of the tensor.
///
/// Note: This operation is deprecated. It will be removed in the future.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.cast_to_block_scaled", results(output_data, output_scale), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), ods("block_size" = C::DialectCases("tosa.block_size", Pick::OneOf(&["BLOCK_SIZE_1", "BLOCK_SIZE_32"]))), kinds(operands = [K::Tensor], results = [K::Tensor, K::Tensor]))]
pub struct CastToBlockScaledOp<'a> {
    #[slot(input_data_ty)]
    pub input_data: ValueId,
    #[attr(dialect = "tosa.block_size")]
    pub block_size: Attribute<'a>,
    pub input_data_ty: Type<'a>,
    pub output_data: Type<'a>,
    pub output_scale: Type<'a>,
}
