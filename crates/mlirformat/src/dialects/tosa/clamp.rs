#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.clamp`: Computes clamp(features, min, max).
///
/// Clamp to an arbitrary minimum and maximum value.
/// Maximum and minimum values are specified as values in the range of the
/// input type.
/// No zero point subtraction is done to the values, thus to clamp to the zero
/// point value, the zero point itself should be supplied as the minimum value.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "tosa.clamp",
    custom,
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ResultsBroadcastableShape,
        SameOperandsAndResultElementType,
        SameOperandsAndResultRank,
        SameOperandsAndResultShape,
        TosaElementwiseOperator,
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
        "input" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ]),
        "output" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ])
    )
)]
pub struct ClampOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub min_val: Attribute<'a>,
    pub max_val: Attribute<'a>,
    #[attr(dialect = "tosa.nan_mode", default = "<PROPAGATE>")]
    pub nan_mode: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

/// `tosa.clamp %input {attrs} : (types) -> t`, an enum by its case alone
impl<'a> crate::Parse<'a> for ClampOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let name = <Self as mlircontext::Op>::SPEC.name;
        let (operands, dict, types, output) = super::read(p, name, 1)?;
        let Ok([input]) = <[ValueId; 1]>::try_from(operands) else { unreachable!() };
        let Ok([input_ty]) = <[Type<'a>; 1]>::try_from(types) else { unreachable!() };
        let mut op = ClampOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, ClampOp::state(ClampOpParts { input, input_ty, output }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for ClampOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ClampOp::parts(p.ssa(), op);
        super::write(p, op, <Self as mlircontext::Op>::SPEC.name, &[parts.input], &[&parts.input_ty], &parts.output)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept clamp_accept_0 {
            input: r#"func.func @clamp_boolean_is_noop(%arg0: tensor<4xi1>) -> tensor<4xi1> {
  %0 = tosa.clamp %arg0 {min_val = false, max_val = true} : (tensor<4xi1>) -> tensor<4xi1>
  return %0 : tensor<4xi1>
}
"#,
            custom: r#"module {
  func.func @clamp_boolean_is_noop(%arg0: tensor<4xi1>) -> tensor<4xi1> {
    %0 = tosa.clamp %arg0 {max_val = true, min_val = false} : (tensor<4xi1>) -> tensor<4xi1>
    return %0 : tensor<4xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4xi1>) -> tensor<4xi1>, sym_name = "clamp_boolean_is_noop"}> ({
  ^bb0(%arg0: tensor<4xi1>):
    %0 = "tosa.clamp"(%arg0) <{max_val = true, min_val = false, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<4xi1>) -> tensor<4xi1>
    "func.return"(%0) : (tensor<4xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept clamp_accept_1 {
            input: r#"func.func @clamp_int8_is_noop(%arg0: tensor<4xi8>) -> tensor<4xi8> {
  %0 = tosa.clamp %arg0 {min_val = -128 : i8, max_val = 127 : i8} :  (tensor<4xi8>) -> tensor<4xi8>
  return %0 : tensor<4xi8>
}
"#,
            custom: r#"module {
  func.func @clamp_int8_is_noop(%arg0: tensor<4xi8>) -> tensor<4xi8> {
    %0 = tosa.clamp %arg0 {max_val = 127 : i8, min_val = -128 : i8} : (tensor<4xi8>) -> tensor<4xi8>
    return %0 : tensor<4xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4xi8>) -> tensor<4xi8>, sym_name = "clamp_int8_is_noop"}> ({
  ^bb0(%arg0: tensor<4xi8>):
    %0 = "tosa.clamp"(%arg0) <{max_val = 127 : i8, min_val = -128 : i8, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<4xi8>) -> tensor<4xi8>
    "func.return"(%0) : (tensor<4xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept clamp_accept_2 {
            input: r#"func.func @clamp_i32_not_noop(%arg0: tensor<4xi32>) -> tensor<4xi32> {
  %0 = tosa.clamp %arg0 {min_val = 1 : i32, max_val = 4 : i32} : (tensor<4xi32>) -> tensor<4xi32>
  return %0 : tensor<4xi32>
}
"#,
            custom: r#"module {
  func.func @clamp_i32_not_noop(%arg0: tensor<4xi32>) -> tensor<4xi32> {
    %0 = tosa.clamp %arg0 {max_val = 4 : i32, min_val = 1 : i32} : (tensor<4xi32>) -> tensor<4xi32>
    return %0 : tensor<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4xi32>) -> tensor<4xi32>, sym_name = "clamp_i32_not_noop"}> ({
  ^bb0(%arg0: tensor<4xi32>):
    %0 = "tosa.clamp"(%arg0) <{max_val = 4 : i32, min_val = 1 : i32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<4xi32>) -> tensor<4xi32>
    "func.return"(%0) : (tensor<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify clamp_reject_verify_3 {
            input: r#"func.func @test_clamp_quantized(%arg0:tensor<?x112x112x32x!quant.uniform<u8:f32, 0.023529412224888802:-128>>) -> (tensor<?x112x112x32x!quant.uniform<u8:f32, 0.023529412224888802:-128>>) {
    %0 = tosa.clamp %arg0 {max_val = 127 : i8, min_val = -128 : i8} : (tensor<?x112x112x32x!quant.uniform<u8:f32, 0.023529412224888802:-128>>) -> tensor<?x112x112x32x!quant.uniform<u8:f32, 0.023529412224888802:-128>>
    return %0 : tensor<?x112x112x32x!quant.uniform<u8:f32, 0.023529412224888802:-128>>
}
"#,
            error: r#"'tosa.clamp' op min/max attributes types are incompatible with input/output element types."#,
        }
    }
}
