#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.max_pool2d_adaptive`: Performs max pooling on the input.
///
/// This performs a max pooling over the given input tensor. A sliding window of
/// size given by <kernel size> is passed over the input tensor, with the
/// maximum value being placed in the output tensor.
/// Compared to MAX_POOL2D, MAX_POOL2D_ADAPTIVE has the kernel, stride,
/// pad arguments as inputs rather than attributes.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "tosa.max_pool2d_adaptive",
    custom,
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    ods("nan_mode" = C::DialectCases(
        "tosa.nan_mode",
        Pick::OneOf(&[
            "PROPAGATE",
            "IGNORE"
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
pub struct MaxPool2dAdaptiveOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(kernel_ty)]
    pub kernel: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[slot(pad_ty)]
    pub pad: ValueId,
    #[attr(dialect = "tosa.nan_mode", default = "<PROPAGATE>")]
    pub nan_mode: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub kernel_ty: Type<'a>,
    pub stride_ty: Type<'a>,
    pub pad_ty: Type<'a>,
    pub output: Type<'a>,
}

/// `tosa.max_pool2d_adaptive %operands {attrs} : (types) -> results`, an enum by its case alone
impl<'a> crate::Parse<'a> for MaxPool2dAdaptiveOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (operands, dict, types, results) = super::read_any(p, <Self as mlircontext::Op>::SPEC.name)?;
        if operands.len() != 4 {
            return p.err("expected 4 operands");
        }
        let input = operands[0];
        let input_ty = types[0].clone();
        let kernel = operands[0 + 1];
        let kernel_ty = types[0 + 1].clone();
        let stride = operands[0 + 1 + 1];
        let stride_ty = types[0 + 1 + 1].clone();
        let pad = operands[0 + 1 + 1 + 1];
        let pad_ty = types[0 + 1 + 1 + 1].clone();
        if results.len() != 1 {
            return p.err("expected 1 result types");
        }
        let output = results[0].clone();
        let mut op = MaxPool2dAdaptiveOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, MaxPool2dAdaptiveOp::state(MaxPool2dAdaptiveOpParts { input, kernel, stride, pad, input_ty, kernel_ty, stride_ty, pad_ty, output }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for MaxPool2dAdaptiveOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = MaxPool2dAdaptiveOp::parts(p.ssa(), op);
        let operands: Vec<ValueId> = [core::slice::from_ref(&parts.input), core::slice::from_ref(&parts.kernel), core::slice::from_ref(&parts.stride), core::slice::from_ref(&parts.pad)].concat();
        let types: Vec<Type<'a>> = [core::slice::from_ref(&parts.input_ty), core::slice::from_ref(&parts.kernel_ty), core::slice::from_ref(&parts.stride_ty), core::slice::from_ref(&parts.pad_ty)].concat();
        let results: Vec<Type<'a>> = [core::slice::from_ref(&parts.output)].concat();
        let (types, results): (Vec<&Type<'_>>, Vec<&Type<'_>>) = (types.iter().collect(), results.iter().collect());
        super::write_any(p, op, <Self as mlircontext::Op>::SPEC.name, &operands, &types, &results)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept max_pool2d_adaptive_accept_0 {
            input: r#"func.func @test_maxpool2d_adaptive(%arg0: tensor<1x32x32x8xf32>) -> tensor<1x32x32x8xf32> { 
  %kernel = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %stride = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %pad = tosa.const_shape {values = dense<[0, 0, 0, 0]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %0 = tosa.max_pool2d_adaptive %arg0, %kernel, %stride, %pad :
         (tensor<1x32x32x8xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x32x32x8xf32>
  return %0 : tensor<1x32x32x8xf32>
}
"#,
            custom: r#"module {
  func.func @test_maxpool2d_adaptive(%arg0: tensor<1x32x32x8xf32>) -> tensor<1x32x32x8xf32> {
    %0 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.const_shape  {values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
    %3 = tosa.max_pool2d_adaptive %arg0, %0, %1, %2 : (tensor<1x32x32x8xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x32x32x8xf32>
    return %3 : tensor<1x32x32x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x32x32x8xf32>) -> tensor<1x32x32x8xf32>, sym_name = "test_maxpool2d_adaptive"}> ({
  ^bb0(%arg0: tensor<1x32x32x8xf32>):
    %0 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.const_shape"() <{values = dense<0> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %3 = "tosa.max_pool2d_adaptive"(%arg0, %0, %1, %2) <{nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1x32x32x8xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x32x32x8xf32>
    "func.return"(%3) : (tensor<1x32x32x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept max_pool2d_adaptive_accept_1 {
            input: r#"func.func @test_max_pool2d_adaptive_bf16(%arg0: tensor<1x32x32x8xbf16>) -> tensor<1x32x32x8xbf16> {
  %kernel = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %stride = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %pad = tosa.const_shape {values = dense<[0, 0, 0, 0]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %0 = tosa.max_pool2d_adaptive %arg0, %kernel, %stride, %pad : (tensor<1x32x32x8xbf16>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x32x32x8xbf16>
  return %0 : tensor<1x32x32x8xbf16>
}
"#,
            custom: r#"module {
  func.func @test_max_pool2d_adaptive_bf16(%arg0: tensor<1x32x32x8xbf16>) -> tensor<1x32x32x8xbf16> {
    %0 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.const_shape  {values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
    %3 = tosa.max_pool2d_adaptive %arg0, %0, %1, %2 : (tensor<1x32x32x8xbf16>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x32x32x8xbf16>
    return %3 : tensor<1x32x32x8xbf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x32x32x8xbf16>) -> tensor<1x32x32x8xbf16>, sym_name = "test_max_pool2d_adaptive_bf16"}> ({
  ^bb0(%arg0: tensor<1x32x32x8xbf16>):
    %0 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.const_shape"() <{values = dense<0> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %3 = "tosa.max_pool2d_adaptive"(%arg0, %0, %1, %2) <{nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1x32x32x8xbf16>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x32x32x8xbf16>
    "func.return"(%3) : (tensor<1x32x32x8xbf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept max_pool2d_adaptive_accept_2 {
            input: r#"func.func @canonicalize_max_pool2d_adaptive(%arg0: tensor<1x32x32x8xf32>) -> tensor<1x31x32x8xf32> {
  %kernel = tosa.const_shape {values = dense<[2, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %stride = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %pad = tosa.const_shape {values = dense<[0, 0, 0, 0]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %0 = tosa.max_pool2d_adaptive %arg0, %kernel, %stride, %pad {nan_mode = IGNORE} :
         (tensor<1x32x32x8xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x31x32x8xf32>
  return %0 : tensor<1x31x32x8xf32>
}
"#,
            custom: r#"module {
  func.func @canonicalize_max_pool2d_adaptive(%arg0: tensor<1x32x32x8xf32>) -> tensor<1x31x32x8xf32> {
    %0 = tosa.const_shape  {values = dense<[2, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.const_shape  {values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
    %3 = tosa.max_pool2d_adaptive %arg0, %0, %1, %2 {nan_mode = IGNORE} : (tensor<1x32x32x8xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x31x32x8xf32>
    return %3 : tensor<1x31x32x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x32x32x8xf32>) -> tensor<1x31x32x8xf32>, sym_name = "canonicalize_max_pool2d_adaptive"}> ({
  ^bb0(%arg0: tensor<1x32x32x8xf32>):
    %0 = "tosa.const_shape"() <{values = dense<[2, 1]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.const_shape"() <{values = dense<0> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %3 = "tosa.max_pool2d_adaptive"(%arg0, %0, %1, %2) <{nan_mode = #tosa.nan_mode<IGNORE>}> : (tensor<1x32x32x8xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x31x32x8xf32>
    "func.return"(%3) : (tensor<1x31x32x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify max_pool2d_adaptive_reject_verify_3 {
            input: r#"func.func @test_maxpool2d_adaptive_invalid_kernel(%arg0: tensor<1x32x32x8xf32>) -> tensor<1x2x32x8xf32> {
  %kernel = tosa.const_shape {values = dense<[0, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %stride = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %pad = tosa.const_shape {values = dense<[0, 0, 0, 0]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %0 = tosa.max_pool2d_adaptive %arg0, %kernel, %stride, %pad :
         (tensor<1x32x32x8xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x2x32x8xf32>
  return %0 : tensor<1x2x32x8xf32>
}
"#,
            error: r#"'tosa.max_pool2d_adaptive' op expect all kernel values to be >= 1, got 0, 1"#,
        }
        reject_verify max_pool2d_adaptive_reject_verify_4 {
            input: r#"func.func @test_maxpool2d_adaptive_unexpected_output_width(%arg0: tensor<1x32x32x8xf32>) -> tensor<1x32x2x8xf32> {
  %kernel = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %stride = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %pad = tosa.const_shape {values = dense<[0, 0, 0, 0]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %0 = tosa.max_pool2d_adaptive %arg0, %kernel, %stride, %pad :
         (tensor<1x32x32x8xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x32x2x8xf32>
  return %0 : tensor<1x32x2x8xf32>
}
"#,
            error: r#"'tosa.max_pool2d_adaptive' op calculated output width did not match expected: calculated=32, expected=2"#,
        }
    }
}
