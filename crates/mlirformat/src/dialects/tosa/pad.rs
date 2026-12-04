#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.pad`: Pads a tensor with value specified.
///
/// Pads a tensor along the borders of each dimension with a supplied value.
/// Returns a new tensor with the padding included. The pad_const value includes
/// the zero point if the tensor uses a zero point.
///
/// Example:
///
/// ```mlir
/// %pad_const = "tosa.const"() {values = dense<3.14> : tensor<1xf32>} : () -> tensor<1xf32>
/// %padding = tosa.const_shape {values = dense<[1, 2, 3, 4]> : tensor<4xindex>} : () -> !tosa.shape<4>
/// tosa.pad %arg0, %padding, %pad_const: (tensor<1x2xf32>, !tosa.shape<4>, tensor<1xf32>)  -> (tensor<4x9xf32>)
/// ```
///
/// Example 2:
///
/// ```mlir
/// %pad_const = "tosa.const"() {values = dense<3.14> : tensor<1xf32>} : () -> tensor<1xf32>
/// %padding = tosa.const_shape {values = dense<[-1, 2, 3, 4]> : tensor<4xindex>} : () -> !tosa.shape<4>
/// tosa.pad %arg0, %padding, %pad_const : (tensor<1x2xf32>, !tosa.shape<4>, tensor<1xf32>)  -> (tensor<?x9xf32>)
/// ```
#[mlir::op("tosa.pad", format = "$input1 `,` $padding `,` $pad_const attr-dict `:` functional-type($input1 $padding $pad_const, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Any, K::Any], results = [K::Tensor]))]
pub struct PadOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(padding_ty)]
    pub padding: ValueId,
    #[slot(pad_const_ty)]
    pub pad_const: ValueId,
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub padding_ty: Type<'a>,
    pub pad_const_ty: Type<'a>,
    pub output: Type<'a>,
}
