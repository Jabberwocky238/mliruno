#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Tosa as Rules;
use crate::Attribute;
use crate::Type;

/// `tosa.rescale`: Tosa rescale operator.
///
/// RESCALE is defined using an integer multiply, add, and shift.
///
/// Rescale supports two precisions of multiplier: 16-bit and 32-bit. The 32-bit multiplier
/// version supports two rounding modes to enable simpler lowering of existing frameworks
/// that use two stage rounding. All arithmetic is designed so that it does not overflow a
/// 64-bit accumulator and that the result fits in 32 bits. In particular, a 48-bit value
/// cannot be scaled with the 32-bit multiplier because the accumulator would need to have
/// 80 bits.
///
/// The shift and value range are limited to allow a variety of implementations. The limit
/// of 62 on shift allows the shift to be decomposed as two right shifts of 31.
///
/// This operation is not pure. Undefined behaviour may occur if the calculated
/// result underflows or overflows.
///
/// Supported rescalings:
/// * This table is showing the supported conversions from the TOSA Specification.
/// * The MLIR dialect here can be used to represent other conversions.
///
/// | Mode                   | Input | Output | Unsigned input | Unsigned output |
/// |------------------------|-------|--------|----------------|-----------------|
/// | signed 16 to 16        | int16 | int16  |  false         |  false          |
/// | signed 16 to 32        | int16 | int32  |  false         |  false          |
/// | signed 16 to 8         | int16 | int8   |  false         |  false          |
/// | signed 32 to 16        | int32 | int16  |  false         |  false          |
/// | signed 32 to 32        | int32 | int32  |  false         |  false          |
/// | signed 32 to 8         | int32 | int8   |  false         |  false          |
/// | signed 8 to 16         | int8  | int16  |  false         |  false          |
/// | signed 8 to 32         | int8  | int32  |  false         |  false          |
/// | signed 8 to 8          | int8  | int8   |  false         |  false          |
/// | signed 48 to 16        | int48 | int16  |  false         |  false          |
/// | signed 48 to 32        | int48 | int32  |  false         |  false          |
/// | signed 48 to 8         | int48 | int8   |  false         |  false          |
/// | unsigned 8 to signed 8 | uint8 | int8   |  true          |  false          |
/// | signed 8 to unsigned 8 | int8  | uint8  |  false         |  true           |
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "tosa.rescale",
    custom,
    results(output),
    traits(
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    ods(
        "scale32" = C::Bool,
        "rounding_mode" = C::DialectCases(
            "tosa.rounding_mode",
            Pick::OneOf(&[
                "SINGLE_ROUND",
                "INEXACT_ROUND",
                "DOUBLE_ROUND"
            ])
        ),
        "per_channel" = C::Bool,
        "input_unsigned" = C::Bool,
        "output_unsigned" = C::Bool
    ),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor,
            K::Tensor,
            K::Any,
            K::Any
        ],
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
        "multiplier" = Tp::And(&[
            Tp::RankedTensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                )
            ]))
        ]),
        "shift" = Tp::And(&[
            Tp::RankedTensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ))
        ]),
        "input_zp" = Tp::Or(&[
            Tp::And(&[
                Tp::UnrankedTensor,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ]))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::DimsOne,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ]))
            ])
        ]),
        "output_zp" = Tp::Or(&[
            Tp::And(&[
                Tp::UnrankedTensor,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ]))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::DimsOne,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ]))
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
    ),
    verifier
)]
pub struct RescaleOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(multiplier_ty)]
    pub multiplier: ValueId,
    #[slot(shift_ty)]
    pub shift: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    pub scale32: Attribute<'a>,
    #[attr(dialect = "tosa.rounding_mode")]
    pub rounding_mode: Attribute<'a>,
    pub per_channel: Attribute<'a>,
    pub input_unsigned: Attribute<'a>,
    pub output_unsigned: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub multiplier_ty: Type<'a>,
    pub shift_ty: Type<'a>,
    pub input_zp_ty: Type<'a>,
    pub output_zp_ty: Type<'a>,
    pub output: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for RescaleOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            if !typed {
                        return Ok(());
                    }
                    fn elem<'t>(t: Option<&'t Type<'t>>) -> Option<&'t Type<'t>> {
                        match t {
                            Some(Type::Shaped(s)) => Some(&*s.elem),
                            _ => None,
                        }
                    }
            if matches!(crate::Op::prop(self, "per_channel").as_ref(), Some(Attribute::Bool(true) | Attribute::Unit))
                && __inputs.first().and_then(Rules::rank) == Some(0)
            {
                return Err("requires input to be at least rank 1 when per_channel is true, but got rank 0".into());
            }
            Ok(())
        })?;
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            if __inputs.len() != v.ssa().operands(op).len() || __outputs.len() != v.ssa().results(op).len() {
                        return Ok(());
                    }
            let (ins, out) = (&__inputs, __outputs.first());
            let dims = |i: usize| ins.get(i).and_then(Rules::dims);
            if let Some(i) = dims(0) {
                Rules::out_compatible(out, &i)?;
            }
            Ok(())
        })
    }
}

/// `tosa.rescale %input, %multiplier, %shift, %input_zp, %output_zp {attrs} : (types) -> t`, an enum by its case alone
impl<'a> crate::Parse<'a> for RescaleOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let name = <Self as mlircontext::Op>::SPEC.name;
        let (operands, dict, types, output) = super::read(p, name, 5)?;
        let Ok([input, multiplier, shift, input_zp, output_zp]) = <[ValueId; 5]>::try_from(operands) else { unreachable!() };
        let Ok([input_ty, multiplier_ty, shift_ty, input_zp_ty, output_zp_ty]) = <[Type<'a>; 5]>::try_from(types) else { unreachable!() };
        let mut op = RescaleOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, RescaleOp::state(RescaleOpParts { input, multiplier, shift, input_zp, output_zp, input_ty, multiplier_ty, shift_ty, input_zp_ty, output_zp_ty, output }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for RescaleOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = RescaleOp::parts(p.ssa(), op);
        super::write(p, op, <Self as mlircontext::Op>::SPEC.name, &[parts.input, parts.multiplier, parts.shift, parts.input_zp, parts.output_zp], &[&parts.input_ty, &parts.multiplier_ty, &parts.shift_ty, &parts.input_zp_ty, &parts.output_zp_ty], &parts.output)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rescale_accept_0 {
            input: r#"func.func @test_rescale_non_const_multiplier(%arg0: tensor<13x21x3xi32>, %multiplier: tensor<1xi32>) -> tensor<13x21x3xi32> {
  %zps = "tosa.const"() {values = dense<0> : tensor<1xi32> } : () -> tensor<1xi32>
  %shift = "tosa.const"() {values = dense<30> : tensor<1xi8> } : () -> tensor<1xi8>
  %0 = tosa.rescale %arg0, %multiplier, %shift, %zps, %zps {rounding_mode = SINGLE_ROUND, per_channel = false, scale32 = true, input_unsigned = false, output_unsigned = false} : (tensor<13x21x3xi32>, tensor<1xi32>, tensor<1xi8>, tensor<1xi32>, tensor<1xi32>) -> tensor<13x21x3xi32>
  return %0 : tensor<13x21x3xi32>
}
"#,
            custom: r#"module {
  func.func @test_rescale_non_const_multiplier(%arg0: tensor<13x21x3xi32>, %arg1: tensor<1xi32>) -> tensor<13x21x3xi32> {
    %0 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.const"() <{values = dense<30> : tensor<1xi8>}> : () -> tensor<1xi8>
    %2 = tosa.rescale %arg0, %arg1, %1, %0, %0 {input_unsigned = false, output_unsigned = false, per_channel = false, rounding_mode = SINGLE_ROUND, scale32 = true} : (tensor<13x21x3xi32>, tensor<1xi32>, tensor<1xi8>, tensor<1xi32>, tensor<1xi32>) -> tensor<13x21x3xi32>
    return %2 : tensor<13x21x3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xi32>, tensor<1xi32>) -> tensor<13x21x3xi32>, sym_name = "test_rescale_non_const_multiplier"}> ({
  ^bb0(%arg0: tensor<13x21x3xi32>, %arg1: tensor<1xi32>):
    %0 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.const"() <{values = dense<30> : tensor<1xi8>}> : () -> tensor<1xi8>
    %2 = "tosa.rescale"(%arg0, %arg1, %1, %0, %0) <{input_unsigned = false, output_unsigned = false, per_channel = false, rounding_mode = #tosa.rounding_mode<SINGLE_ROUND>, scale32 = true}> : (tensor<13x21x3xi32>, tensor<1xi32>, tensor<1xi8>, tensor<1xi32>, tensor<1xi32>) -> tensor<13x21x3xi32>
    "func.return"(%2) : (tensor<13x21x3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rescale_accept_1 {
            input: r#"func.func @test_rescale_non_const_shift(%arg0: tensor<13x21x3xi32>, %shift: tensor<1xi8>) -> tensor<13x21x3xi32> {
  %zps = "tosa.const"() {values = dense<0> : tensor<1xi32> } : () -> tensor<1xi32>
  %multiplier = "tosa.const"() {values = dense<1073741824> : tensor<1xi32> } : () -> tensor<1xi32>
  %0 = tosa.rescale %arg0, %multiplier, %shift, %zps, %zps {rounding_mode = SINGLE_ROUND, per_channel = false, scale32 = true, input_unsigned = false, output_unsigned = false} : (tensor<13x21x3xi32>, tensor<1xi32>, tensor<1xi8>, tensor<1xi32>, tensor<1xi32>) -> tensor<13x21x3xi32>
  return %0 : tensor<13x21x3xi32>
}
"#,
            custom: r#"module {
  func.func @test_rescale_non_const_shift(%arg0: tensor<13x21x3xi32>, %arg1: tensor<1xi8>) -> tensor<13x21x3xi32> {
    %0 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.const"() <{values = dense<1073741824> : tensor<1xi32>}> : () -> tensor<1xi32>
    %2 = tosa.rescale %arg0, %1, %arg1, %0, %0 {input_unsigned = false, output_unsigned = false, per_channel = false, rounding_mode = SINGLE_ROUND, scale32 = true} : (tensor<13x21x3xi32>, tensor<1xi32>, tensor<1xi8>, tensor<1xi32>, tensor<1xi32>) -> tensor<13x21x3xi32>
    return %2 : tensor<13x21x3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xi32>, tensor<1xi8>) -> tensor<13x21x3xi32>, sym_name = "test_rescale_non_const_shift"}> ({
  ^bb0(%arg0: tensor<13x21x3xi32>, %arg1: tensor<1xi8>):
    %0 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.const"() <{values = dense<1073741824> : tensor<1xi32>}> : () -> tensor<1xi32>
    %2 = "tosa.rescale"(%arg0, %1, %arg1, %0, %0) <{input_unsigned = false, output_unsigned = false, per_channel = false, rounding_mode = #tosa.rounding_mode<SINGLE_ROUND>, scale32 = true}> : (tensor<13x21x3xi32>, tensor<1xi32>, tensor<1xi8>, tensor<1xi32>, tensor<1xi32>) -> tensor<13x21x3xi32>
    "func.return"(%2) : (tensor<13x21x3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rescale_accept_2 {
            input: r#"func.func @test_rescale_unsigned_zp(%arg0: tensor<1x1xui8>) -> tensor<1x1xi8> {
  %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
  %1 = "tosa.const"() <{values = dense<1> : tensor<1xi8>}> : () -> tensor<1xi8>
  %2 = "tosa.const"() <{values = dense<254> : tensor<1xui8>}> : () -> tensor<1xui8>
  %3 = "tosa.const"() <{values = dense<2> : tensor<1xi8>}> : () -> tensor<1xi8>
  %r = tosa.rescale %arg0, %0, %1, %2, %3 {input_unsigned = true, output_unsigned = false, per_channel = false, rounding_mode = SINGLE_ROUND, scale32 = true} : (tensor<1x1xui8>, tensor<1xi32>, tensor<1xi8>, tensor<1xui8>, tensor<1xi8>) -> tensor<1x1xi8>
  return %r : tensor<1x1xi8>
}
"#,
            custom: r#"module {
  func.func @test_rescale_unsigned_zp(%arg0: tensor<1x1xui8>) -> tensor<1x1xi8> {
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.const"() <{values = dense<1> : tensor<1xi8>}> : () -> tensor<1xi8>
    %2 = "tosa.const"() <{values = dense<254> : tensor<1xui8>}> : () -> tensor<1xui8>
    %3 = "tosa.const"() <{values = dense<2> : tensor<1xi8>}> : () -> tensor<1xi8>
    %4 = tosa.rescale %arg0, %0, %1, %2, %3 {input_unsigned = true, output_unsigned = false, per_channel = false, rounding_mode = SINGLE_ROUND, scale32 = true} : (tensor<1x1xui8>, tensor<1xi32>, tensor<1xi8>, tensor<1xui8>, tensor<1xi8>) -> tensor<1x1xi8>
    return %4 : tensor<1x1xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x1xui8>) -> tensor<1x1xi8>, sym_name = "test_rescale_unsigned_zp"}> ({
  ^bb0(%arg0: tensor<1x1xui8>):
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.const"() <{values = dense<1> : tensor<1xi8>}> : () -> tensor<1xi8>
    %2 = "tosa.const"() <{values = dense<254> : tensor<1xui8>}> : () -> tensor<1xui8>
    %3 = "tosa.const"() <{values = dense<2> : tensor<1xi8>}> : () -> tensor<1xi8>
    %4 = "tosa.rescale"(%arg0, %0, %1, %2, %3) <{input_unsigned = true, output_unsigned = false, per_channel = false, rounding_mode = #tosa.rounding_mode<SINGLE_ROUND>, scale32 = true}> : (tensor<1x1xui8>, tensor<1xi32>, tensor<1xi8>, tensor<1xui8>, tensor<1xi8>) -> tensor<1x1xi8>
    "func.return"(%4) : (tensor<1x1xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify rescale_reject_verify_3 {
            input: r#"func.func @test_error_scalar_input_with_per_channel(%arg0: tensor<i8>) -> tensor<i16> {
  %multiplier = "tosa.const"() {values = dense<4> : tensor<1xi32> } : () -> tensor<1xi32>
  %shift = "tosa.const"() {values = dense<2> : tensor<1xi8> } : () -> tensor<1xi8>
  %input_zp = "tosa.const"() {values = dense<0> : tensor<1xi8>} : () -> tensor<1xi8>
  %output_zp = "tosa.const"() {values = dense<0> : tensor<1xi16>} : () -> tensor<1xi16>
  %0 = tosa.rescale %arg0, %multiplier, %shift, %input_zp, %output_zp {scale32 = true, rounding_mode = SINGLE_ROUND, per_channel = true, input_unsigned = false, output_unsigned = false} : (tensor<i8>, tensor<1xi32>, tensor<1xi8>, tensor<1xi8>, tensor<1xi16>) -> tensor<i16>
  return %0 : tensor<i16>
}
"#,
            error: r#"'tosa.rescale' op requires input to be at least rank 1 when per_channel is true, but got rank 0"#,
        }
        reject_verify rescale_reject_verify_4 {
            input: r#"func.func @test_rescale_invalid_static_output_shape(%arg0: tensor<13x21x3xi8>) -> tensor<13x21x4xi8> {
  %multiplier = "tosa.const"() <{values = dense<42> : tensor<1xi16>}> : () -> tensor<1xi16>
  %shift = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
  %input_zp = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
  %output_zp = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
  %0 = tosa.rescale %arg0, %multiplier, %shift, %input_zp, %output_zp {scale32 = false, rounding_mode = SINGLE_ROUND, per_channel = false, input_unsigned = false, output_unsigned = false} : (tensor<13x21x3xi8>, tensor<1xi16>, tensor<1xi8>, tensor<1xi8>, tensor<1xi8>) -> tensor<13x21x4xi8>
  return %0 : tensor<13x21x4xi8>
}
"#,
            error: r#"'tosa.rescale' op expected output shape 13, 21, 4 to be compatible with inferred shape 13, 21, 3"#,
        }
    }
}

