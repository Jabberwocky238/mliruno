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
#[mlir::op(
    "tosa.cast_from_block_scaled",
    custom,
    results(output_data),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    ods("block_size" = C::DialectCases(
        "tosa.block_size",
        Pick::OneOf(&[
            "BLOCK_SIZE_1",
            "BLOCK_SIZE_32"
        ])
    )),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    ),
    types(
        "input_data" = Tp::Or(&[
            Tp::And(&[
                Tp::UnrankedTensor,
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F4E2M1FN),
                    Tp::Float(FloatKind::F6E2M3FN),
                    Tp::Float(FloatKind::F6E3M2FN),
                    Tp::Dialect("tosa.mxint8")
                ]))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F4E2M1FN),
                    Tp::Float(FloatKind::F6E2M3FN),
                    Tp::Float(FloatKind::F6E3M2FN),
                    Tp::Dialect("tosa.mxint8")
                ]))
            ])
        ]),
        "input_scale" = Tp::Or(&[
            Tp::And(&[
                Tp::UnrankedTensor,
                Tp::Elem(&Tp::Float(FloatKind::F8E8M0FNU))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Float(FloatKind::F8E8M0FNU))
            ])
        ]),
        "output_data" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ])
        ])
    )
)]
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

/// `tosa.cast_from_block_scaled %operands {attrs} : (types) -> results`, an enum by its case alone
impl<'a> crate::Parse<'a> for CastFromBlockScaledOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (operands, dict, types, results) = super::read_any(p, <Self as mlircontext::Op>::SPEC.name)?;
        if operands.len() != 2 {
            return p.err("expected 2 operands");
        }
        let input_data = operands[0];
        let input_data_ty = types[0].clone();
        let input_scale = operands[0 + 1];
        let input_scale_ty = types[0 + 1].clone();
        if results.len() != 1 {
            return p.err("expected 1 result types");
        }
        let output_data = results[0].clone();
        let mut op = CastFromBlockScaledOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, CastFromBlockScaledOp::state(CastFromBlockScaledOpParts { input_data, input_scale, input_data_ty, input_scale_ty, output_data }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for CastFromBlockScaledOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = CastFromBlockScaledOp::parts(p.ssa(), op);
        let operands: Vec<ValueId> = [core::slice::from_ref(&parts.input_data), core::slice::from_ref(&parts.input_scale)].concat();
        let types: Vec<Type<'a>> = [core::slice::from_ref(&parts.input_data_ty), core::slice::from_ref(&parts.input_scale_ty)].concat();
        let results: Vec<Type<'a>> = [core::slice::from_ref(&parts.output_data)].concat();
        let (types, results): (Vec<&Type<'_>>, Vec<&Type<'_>>) = (types.iter().collect(), results.iter().collect());
        super::write_any(p, op, <Self as mlircontext::Op>::SPEC.name, &operands, &types, &results)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cast_from_block_scaled_accept_0 {
            input: r#"func.func @test_cast_from_block_scaled_unranked(%arg0: tensor<*xf4E2M1FN>, %arg1: tensor<*xf8E8M0FNU>) -> tensor<*xf32> {
  %0 = tosa.cast_from_block_scaled %arg0, %arg1 {block_size = #tosa.block_size<BLOCK_SIZE_32> : i32} : (tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>) -> tensor<*xf32>
  return %0 : tensor<*xf32>
}
"#,
            custom: r#"module {
  func.func @test_cast_from_block_scaled_unranked(%arg0: tensor<*xf4E2M1FN>, %arg1: tensor<*xf8E8M0FNU>) -> tensor<*xf32> {
    %0 = tosa.cast_from_block_scaled %arg0, %arg1 {block_size = BLOCK_SIZE_32} : (tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>) -> tensor<*xf32>
    return %0 : tensor<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>) -> tensor<*xf32>, sym_name = "test_cast_from_block_scaled_unranked"}> ({
  ^bb0(%arg0: tensor<*xf4E2M1FN>, %arg1: tensor<*xf8E8M0FNU>):
    %0 = "tosa.cast_from_block_scaled"(%arg0, %arg1) <{block_size = #tosa.block_size<BLOCK_SIZE_32>}> : (tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>) -> tensor<*xf32>
    "func.return"(%0) : (tensor<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cast_from_block_scaled_accept_1 {
            input: r#"func.func @test_cast_from_block_scaled(%arg0: tensor<4x32xf4E2M1FN>, %arg1: tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32> {
  %0 = tosa.cast_from_block_scaled %arg0, %arg1 {block_size = #tosa.block_size<BLOCK_SIZE_32> : i32} : (tensor<4x32xf4E2M1FN>, tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32>
  return %0 : tensor<4x32xf32>
}
"#,
            custom: r#"module {
  func.func @test_cast_from_block_scaled(%arg0: tensor<4x32xf4E2M1FN>, %arg1: tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32> {
    %0 = tosa.cast_from_block_scaled %arg0, %arg1 {block_size = BLOCK_SIZE_32} : (tensor<4x32xf4E2M1FN>, tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32>
    return %0 : tensor<4x32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x32xf4E2M1FN>, tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32>, sym_name = "test_cast_from_block_scaled"}> ({
  ^bb0(%arg0: tensor<4x32xf4E2M1FN>, %arg1: tensor<4x1xf8E8M0FNU>):
    %0 = "tosa.cast_from_block_scaled"(%arg0, %arg1) <{block_size = #tosa.block_size<BLOCK_SIZE_32>}> : (tensor<4x32xf4E2M1FN>, tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32>
    "func.return"(%0) : (tensor<4x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cast_from_block_scaled_accept_2 {
            input: r#"func.func @test_cast_from_block_scaled_static(%arg0: tensor<4x32xf4E2M1FN>, %arg1: tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32> {
  %0 = tosa.cast_from_block_scaled %arg0, %arg1 {block_size = #tosa.block_size<BLOCK_SIZE_32> : i32} : (tensor<4x32xf4E2M1FN>, tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32>
  return %0 : tensor<4x32xf32>
}
"#,
            custom: r#"module {
  func.func @test_cast_from_block_scaled_static(%arg0: tensor<4x32xf4E2M1FN>, %arg1: tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32> {
    %0 = tosa.cast_from_block_scaled %arg0, %arg1 {block_size = BLOCK_SIZE_32} : (tensor<4x32xf4E2M1FN>, tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32>
    return %0 : tensor<4x32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x32xf4E2M1FN>, tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32>, sym_name = "test_cast_from_block_scaled_static"}> ({
  ^bb0(%arg0: tensor<4x32xf4E2M1FN>, %arg1: tensor<4x1xf8E8M0FNU>):
    %0 = "tosa.cast_from_block_scaled"(%arg0, %arg1) <{block_size = #tosa.block_size<BLOCK_SIZE_32>}> : (tensor<4x32xf4E2M1FN>, tensor<4x1xf8E8M0FNU>) -> tensor<4x32xf32>
    "func.return"(%0) : (tensor<4x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cast_from_block_scaled_reject_verify_3 {
            input: r#"func.func @cast_from_block_scaled_not_scalar(%arg0: tensor<f4E2M1FN>, %arg1: tensor<f8E8M0FNU>) -> tensor<f32> {
  %0 = tosa.cast_from_block_scaled %arg0, %arg1 {block_size = #tosa.block_size<BLOCK_SIZE_32> : i32} : (tensor<f4E2M1FN>, tensor<f8E8M0FNU>) -> tensor<f32>
  return %0 : tensor<f32>
}
"#,
            error: r#"'tosa.cast_from_block_scaled' op operand #0 must be tosa-conformant tensor of at least rank 1, but got 'tensor<f4E2M1FN>'"#,
        }
        reject_verify cast_from_block_scaled_reject_verify_4 {
            input: r#"func.func @cast_from_block_scaled_data_scale_mismatch(%arg0: tensor<4x32xf4E2M1FN>, %arg1: tensor<5x1xf8E8M0FNU>) -> tensor<4x32xf32> {
  %0 = tosa.cast_from_block_scaled %arg0, %arg1 {block_size = #tosa.block_size<BLOCK_SIZE_32> : i32} : (tensor<4x32xf4E2M1FN>, tensor<5x1xf8E8M0FNU>) -> tensor<4x32xf32>
  return %0 : tensor<4x32xf32>
}
"#,
            error: r#"'tosa.cast_from_block_scaled' op require compatible shapes for input_data ('tensor<4x32xf4E2M1FN>') and input_scale ('tensor<5x1xf8E8M0FNU>') except for the last dimension"#,
        }
    }
}
