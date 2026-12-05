#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.max_pool2d`: Performs max pooling on the input.
///
/// This performs a max pooling over the given input tensor. A sliding window of
/// size given by <kernel size> is passed over the input tensor, with the
/// maximum value being placed in the
/// output tensor.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "tosa.max_pool2d",
    custom,
    verifier,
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
        operands = [K::Tensor],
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
pub struct MaxPool2dOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(dense = "i64")]
    pub kernel: Attribute<'a>,
    #[attr(dense = "i64")]
    pub stride: Attribute<'a>,
    #[attr(dense = "i64")]
    pub pad: Attribute<'a>,
    #[attr(dialect = "tosa.nan_mode", default = "<PROPAGATE>")]
    pub nan_mode: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

/// `tosa.max_pool2d %operands {attrs} : (types) -> results`, an enum by its case alone
impl<'a> crate::Parse<'a> for MaxPool2dOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (operands, dict, types, results) = super::read_any(p, <Self as mlircontext::Op>::SPEC.name)?;
        if operands.len() != 1 {
            return p.err("expected 1 operands");
        }
        let input = operands[0];
        let input_ty = types[0].clone();
        if results.len() != 1 {
            return p.err("expected 1 result types");
        }
        let output = results[0].clone();
        let mut op = MaxPool2dOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, MaxPool2dOp::state(MaxPool2dOpParts { input, input_ty, output }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for MaxPool2dOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = MaxPool2dOp::parts(p.ssa(), op);
        let operands: Vec<ValueId> = [core::slice::from_ref(&parts.input)].concat();
        let types: Vec<Type<'a>> = [core::slice::from_ref(&parts.input_ty)].concat();
        let results: Vec<Type<'a>> = [core::slice::from_ref(&parts.output)].concat();
        let (types, results): (Vec<&Type<'_>>, Vec<&Type<'_>>) = (types.iter().collect(), results.iter().collect());
        super::write_any(p, op, <Self as mlircontext::Op>::SPEC.name, &operands, &types, &results)
    }
}

impl<'a> crate::VerifyOp<'a> for MaxPool2dOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::window_attrs(ssa, op, &[("kernel", 1), ("stride", 1), ("pad", 0)])?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept max_pool2d_accept_0 {
            input: r#"func.func @test_max_pool2d_f32(%arg0: tensor<1x32x32x8xf32>) -> tensor<1x32x32x8xf32> {
  %0 = tosa.max_pool2d %arg0 {kernel = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<1x32x32x8xf32>) -> tensor<1x32x32x8xf32>
  return %0 : tensor<1x32x32x8xf32>
}
"#,
            custom: r#"module {
  func.func @test_max_pool2d_f32(%arg0: tensor<1x32x32x8xf32>) -> tensor<1x32x32x8xf32> {
    %0 = tosa.max_pool2d %arg0 {kernel = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<1x32x32x8xf32>) -> tensor<1x32x32x8xf32>
    return %0 : tensor<1x32x32x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x32x32x8xf32>) -> tensor<1x32x32x8xf32>, sym_name = "test_max_pool2d_f32"}> ({
  ^bb0(%arg0: tensor<1x32x32x8xf32>):
    %0 = "tosa.max_pool2d"(%arg0) <{kernel = array<i64: 1, 1>, nan_mode = #tosa.nan_mode<PROPAGATE>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>}> : (tensor<1x32x32x8xf32>) -> tensor<1x32x32x8xf32>
    "func.return"(%0) : (tensor<1x32x32x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept max_pool2d_accept_1 {
            input: r#"func.func @test_max_pool2d_bf16(%arg0: tensor<1x32x32x8xbf16>) -> tensor<1x32x32x8xbf16> {
  %0 = tosa.max_pool2d %arg0 {kernel = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<1x32x32x8xbf16>) -> tensor<1x32x32x8xbf16>
  return %0 : tensor<1x32x32x8xbf16>
}
"#,
            custom: r#"module {
  func.func @test_max_pool2d_bf16(%arg0: tensor<1x32x32x8xbf16>) -> tensor<1x32x32x8xbf16> {
    %0 = tosa.max_pool2d %arg0 {kernel = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<1x32x32x8xbf16>) -> tensor<1x32x32x8xbf16>
    return %0 : tensor<1x32x32x8xbf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x32x32x8xbf16>) -> tensor<1x32x32x8xbf16>, sym_name = "test_max_pool2d_bf16"}> ({
  ^bb0(%arg0: tensor<1x32x32x8xbf16>):
    %0 = "tosa.max_pool2d"(%arg0) <{kernel = array<i64: 1, 1>, nan_mode = #tosa.nan_mode<PROPAGATE>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>}> : (tensor<1x32x32x8xbf16>) -> tensor<1x32x32x8xbf16>
    "func.return"(%0) : (tensor<1x32x32x8xbf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept max_pool2d_accept_2 {
            input: r#"func.func @max_pool2d_fp(%arg0: tensor<1x4x4x1xf32>) -> tensor<1x2x2x1xf32> {
  %res = tosa.max_pool2d %arg0 {kernel = array<i64: 2, 2>, stride = array<i64: 2, 2>, pad = array<i64: 0, 0, 0, 0>, nan_mode = PROPAGATE} : (tensor<1x4x4x1xf32>) -> tensor<1x2x2x1xf32>
  return %res : tensor<1x2x2x1xf32>
}
"#,
            custom: r#"module {
  func.func @max_pool2d_fp(%arg0: tensor<1x4x4x1xf32>) -> tensor<1x2x2x1xf32> {
    %0 = tosa.max_pool2d %arg0 {kernel = array<i64: 2, 2>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 2, 2>} : (tensor<1x4x4x1xf32>) -> tensor<1x2x2x1xf32>
    return %0 : tensor<1x2x2x1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x4x1xf32>) -> tensor<1x2x2x1xf32>, sym_name = "max_pool2d_fp"}> ({
  ^bb0(%arg0: tensor<1x4x4x1xf32>):
    %0 = "tosa.max_pool2d"(%arg0) <{kernel = array<i64: 2, 2>, nan_mode = #tosa.nan_mode<PROPAGATE>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 2, 2>}> : (tensor<1x4x4x1xf32>) -> tensor<1x2x2x1xf32>
    "func.return"(%0) : (tensor<1x2x2x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
