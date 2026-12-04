#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.resize`: Resize operation, supports various resize/upsample modes.
///
/// Resizes a tensor. Resize is only allowed in the H and W dimensions.
///
/// The height dimension is scaled by factor (scale_y_n/scale_y_d). The width
/// dimension is scaled by factor (scale_x_n/scale_x_d).
///
/// The NEAREST_NEIGHBOR mode returns the value of the input tensor closest to
/// the calculated sample position for both floating-point and integer data
/// formats.
///
/// Floating-point BILINEAR mode returns a bilinearly interpolated output value
/// based on the four closest input sample positions.
///
/// For integer BILINEAR interpolation mode, the output value must be scaled by
/// 1/(scale_y_n * scale_x_n) in a following operation to complete the
/// interpolation (for example with a RESCALE operator).
///
/// The output dimensions can be derived from the input dimensions by inverting
/// the scale as described in the pseudocode. The [border_y, border_x] values
/// adjust the output size to allow fractional sampling beyond integer input
/// position (IH - 1,IW - 1).
///
/// The limit MAX_SCALE is applied to each scale ratio after reduction of the
/// ratio. Individual scale numerator and denominator values are allowed to be
/// larger than MAX_SCALE.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "tosa.resize",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    ods("mode" = C::DialectCases(
        "tosa.resize_mode",
        Pick::OneOf(&[
            "NEAREST_NEIGHBOR",
            "BILINEAR"
        ])
    )),
    kinds(
        operands = [
            K::Tensor,
            K::Any,
            K::Any,
            K::Any
        ],
        results = [K::Tensor]
    ),
    types(
        "input" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    4
                )
            ])
        ]),
        "output" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    4
                )
            ])
        ])
    )
)]
pub struct ResizeOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(border_ty)]
    pub border: ValueId,
    #[attr(dialect = "tosa.resize_mode")]
    pub mode: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub scale_ty: Type<'a>,
    pub offset_ty: Type<'a>,
    pub border_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept resize_accept_0 {
            input: r#"func.func @resize_dyn(%input: tensor<?x2x2x1xi8>) -> () {
  %scale = tosa.const_shape { values = dense<[4, 2, 4, 2]> : tensor<4xindex> } : () -> !tosa.shape<4>
  %offset = tosa.const_shape { values = dense<[-1, -1]> : tensor<2xindex> } : () -> !tosa.shape<2>
  %border = tosa.const_shape { values = dense<[1, 1]> : tensor<2xindex> } : () -> !tosa.shape<2>
  %output = tosa.resize %input, %scale, %offset, %border { mode = BILINEAR } : (tensor<?x2x2x1xi8>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>)  -> (tensor<?x4x4x1xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @resize_dyn(%arg0: tensor<?x2x2x1xi8>) {
    %0 = tosa.const_shape  {values = dense<[4, 2, 4, 2]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<-1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %3 = tosa.resize %arg0, %0, %1, %2 {mode = BILINEAR} : (tensor<?x2x2x1xi8>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<?x4x4x1xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x2x2x1xi8>) -> (), sym_name = "resize_dyn"}> ({
  ^bb0(%arg0: tensor<?x2x2x1xi8>):
    %0 = "tosa.const_shape"() <{values = dense<[4, 2, 4, 2]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<-1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %3 = "tosa.resize"(%arg0, %0, %1, %2) <{mode = #tosa.resize_mode<BILINEAR>}> : (tensor<?x2x2x1xi8>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<?x4x4x1xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept resize_accept_1 {
            input: r#"func.func @resize_bilinear_int48(%arg0: tensor<1x19x19x1xi16>) {
  %scale = tosa.const_shape { values = dense<[16, 1, 16, 1]> : tensor<4xindex> } : () -> !tosa.shape<4>
  %offset = tosa.const_shape { values = dense<0> : tensor<2xindex> } : () -> !tosa.shape<2>
  %border = tosa.const_shape { values = dense<0> : tensor<2xindex> } : () -> !tosa.shape<2>
  %0 = tosa.resize %arg0, %scale, %offset, %border {mode = BILINEAR} : (tensor<1x19x19x1xi16>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<1x289x289x1xi48>
           return
}
"#,
            custom: r#"module {
  func.func @resize_bilinear_int48(%arg0: tensor<1x19x19x1xi16>) {
    %0 = tosa.const_shape  {values = dense<[16, 1, 16, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<0> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.const_shape  {values = dense<0> : tensor<2xindex>} : () -> !tosa.shape<2>
    %3 = tosa.resize %arg0, %0, %1, %2 {mode = BILINEAR} : (tensor<1x19x19x1xi16>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<1x289x289x1xi48>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x19x19x1xi16>) -> (), sym_name = "resize_bilinear_int48"}> ({
  ^bb0(%arg0: tensor<1x19x19x1xi16>):
    %0 = "tosa.const_shape"() <{values = dense<[16, 1, 16, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<0> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.const_shape"() <{values = dense<0> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %3 = "tosa.resize"(%arg0, %0, %1, %2) <{mode = #tosa.resize_mode<BILINEAR>}> : (tensor<1x19x19x1xi16>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<1x289x289x1xi48>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept resize_accept_2 {
            input: r#"func.func @resize_bilinear_int(%arg0: tensor<1x19x20x1xi8>) {


















  %scale = tosa.const_shape { values = dense<[16, 1, 16, 1]> : tensor<4xindex> } : () -> !tosa.shape<4>
  %offset = tosa.const_shape { values = dense<0> : tensor<2xindex> } : () -> !tosa.shape<2>
  %border = tosa.const_shape { values = dense<0> : tensor<2xindex> } : () -> !tosa.shape<2>
  %0 = tosa.resize %arg0, %scale, %offset, %border {mode = BILINEAR} : (tensor<1x19x20x1xi8>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<1x289x305x1xi48>
  return
}
"#,
            custom: r#"module {
  func.func @resize_bilinear_int(%arg0: tensor<1x19x20x1xi8>) {
    %0 = tosa.const_shape  {values = dense<[16, 1, 16, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<0> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.const_shape  {values = dense<0> : tensor<2xindex>} : () -> !tosa.shape<2>
    %3 = tosa.resize %arg0, %0, %1, %2 {mode = BILINEAR} : (tensor<1x19x20x1xi8>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<1x289x305x1xi48>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x19x20x1xi8>) -> (), sym_name = "resize_bilinear_int"}> ({
  ^bb0(%arg0: tensor<1x19x20x1xi8>):
    %0 = "tosa.const_shape"() <{values = dense<[16, 1, 16, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<0> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.const_shape"() <{values = dense<0> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %3 = "tosa.resize"(%arg0, %0, %1, %2) <{mode = #tosa.resize_mode<BILINEAR>}> : (tensor<1x19x20x1xi8>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<1x289x305x1xi48>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
