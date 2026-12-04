#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.const_shape`: Constant Shape operator.
///
/// A node containing a constant shape.
///
/// Example:
///
/// ```mlir
/// // Generic form
/// %out = "tosa.const_shape"() {values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
/// ```
#[mlir::op("tosa.const_shape", format = " attr-dict `:` functional-type(, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, TosaOp, TosaResolvableShapeOperands, TosaShapeOperator), effects(), ods("values" = C::Elements { elem: Elem::Index, shape: None }))]
pub struct ConstShapeOp<'a> {
    pub values: Attribute<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}
