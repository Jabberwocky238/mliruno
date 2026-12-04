#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.reshape_block_scaled`: Reshape with support for block scaled tensors.
///
/// Returns a tensor-list with the same type/values as the input, with a new
/// shape specified by the shape argument. Reshape may operate on block-scaled
/// tensors (values tensor followed by scale tensor) of rank 1 or higher; or a
/// single non-block-scaled tensor of any rank. No data conversion happens during
/// a reshape operation. Reshape must retain the relationship between values
/// and their scale in a block for block-scaled content.
///
/// Generic form only (directive `operands`).
#[mlir::op("tosa.reshape_block_scaled", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), ods("block_size" = C::DialectCases("tosa.block_size", Pick::OneOf(&["BLOCK_SIZE_1", "BLOCK_SIZE_32"]))))]
pub struct ReshapeBlockScaledOp<'a> {
    #[slot(input_ty)]
    pub input: Vec<ValueId>,
    #[slot(new_value_shape_ty)]
    pub new_value_shape: ValueId,
    #[attr(dialect = "tosa.block_size")]
    pub block_size: Attribute<'a>,
    pub input_ty: Vec<Type<'a>>,
    #[dtype(strip = "tosa.shape")]
    pub new_value_shape_ty: Type<'a>,
    pub output: Vec<Type<'a>>,
}
