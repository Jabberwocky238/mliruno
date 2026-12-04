#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.const`: Constant operator.
///
/// A node containing constant data for use as the input to an operation. May
/// hold data in any of the supported data formats.
///
/// Example:
///
/// ```mlir
/// // Generic form
/// %out = "tosa.const"() {values = dense<0> : tensor<2x3xi32>} : () -> tensor<2x3xi32>
/// ```
///
/// Generic form only (no assembly format).
#[mlir::op("tosa.const", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, TosaOp, TosaResolvableShapeOperands), effects(), kinds(results = [K::Tensor]))]
pub struct ConstOp<'a> {
    pub values: Attribute<'a>,
    pub output: Type<'a>,
}
