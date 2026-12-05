#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.apply_scale`: Rescale scalar operator for Tosa tensor operators
///
/// Applies rescaling for fixed point values. This behavior is replicated in
/// multiple quantized operations (mul, convolution, rescale, matmul, pooling).
///
/// The commonplace implementation is to use i64 operations to avoid integer
/// overflow with target specific implementations can use native operations to
/// avoid wider than necessary types.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "tosa.apply_scale",
    custom,
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        Scalarizable,
        Tensorizable,
        TosaOp,
        TosaResolvableShapeOperands,
        Vectorizable
    ),
    effects(),
    ods("rounding_mode" = C::DialectCases(
        "tosa.rounding_mode",
        Pick::OneOf(&[
            "SINGLE_ROUND",
            "INEXACT_ROUND",
            "DOUBLE_ROUND"
        ])
    )),
    types(
        "value" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    )
                ]))
            ]),
            Tp::And(&[
                Tp::Tensor,
                Tp::Or(&[
                    Tp::And(&[
                        Tp::RankedTensor,
                        Tp::DimsNonZero
                    ]),
                    Tp::UnrankedTensor
                ]),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    )
                ]))
            ])
        ]),
        "multiplier" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    )
                ]))
            ]),
            Tp::And(&[
                Tp::Tensor,
                Tp::Or(&[
                    Tp::And(&[
                        Tp::RankedTensor,
                        Tp::DimsNonZero
                    ]),
                    Tp::UnrankedTensor
                ]),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    )
                ]))
            ])
        ]),
        "shift" = Tp::Or(&[
            Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ))
            ]),
            Tp::And(&[
                Tp::Tensor,
                Tp::Or(&[
                    Tp::And(&[
                        Tp::RankedTensor,
                        Tp::DimsNonZero
                    ]),
                    Tp::UnrankedTensor
                ]),
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ))
            ])
        ]),
        "output" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    )
                ]))
            ]),
            Tp::And(&[
                Tp::Tensor,
                Tp::Or(&[
                    Tp::And(&[
                        Tp::RankedTensor,
                        Tp::DimsNonZero
                    ]),
                    Tp::UnrankedTensor
                ]),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    )
                ]))
            ])
        ])
    )
)]
pub struct ApplyScaleOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(multiplier_ty)]
    pub multiplier: ValueId,
    #[slot(shift_ty)]
    pub shift: ValueId,
    #[attr(dialect = "tosa.rounding_mode")]
    pub rounding_mode: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub multiplier_ty: Type<'a>,
    pub shift_ty: Type<'a>,
    pub output: Type<'a>,
}

/// `tosa.apply_scale %operands {attrs} : (types) -> results`, an enum by its case alone
impl<'a> crate::Parse<'a> for ApplyScaleOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (operands, dict, types, results) = super::read_any(p, <Self as mlircontext::Op>::SPEC.name)?;
        if operands.len() != 3 {
            return p.err("expected 3 operands");
        }
        let value = operands[0];
        let value_ty = types[0].clone();
        let multiplier = operands[0 + 1];
        let multiplier_ty = types[0 + 1].clone();
        let shift = operands[0 + 1 + 1];
        let shift_ty = types[0 + 1 + 1].clone();
        if results.len() != 1 {
            return p.err("expected 1 result types");
        }
        let output = results[0].clone();
        let mut op = ApplyScaleOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, ApplyScaleOp::state(ApplyScaleOpParts { value, multiplier, shift, value_ty, multiplier_ty, shift_ty, output }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for ApplyScaleOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ApplyScaleOp::parts(p.ssa(), op);
        let operands: Vec<ValueId> = [core::slice::from_ref(&parts.value), core::slice::from_ref(&parts.multiplier), core::slice::from_ref(&parts.shift)].concat();
        let types: Vec<Type<'a>> = [core::slice::from_ref(&parts.value_ty), core::slice::from_ref(&parts.multiplier_ty), core::slice::from_ref(&parts.shift_ty)].concat();
        let results: Vec<Type<'a>> = [core::slice::from_ref(&parts.output)].concat();
        let (types, results): (Vec<&Type<'_>>, Vec<&Type<'_>>) = (types.iter().collect(), results.iter().collect());
        super::write_any(p, op, <Self as mlircontext::Op>::SPEC.name, &operands, &types, &results)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_scale_accept_0 {
            input: r#"func.func @apply_scale_test_i48(%arg0 : i48, %arg1 : i32, %arg2 : i8) -> (i32) {




  %res = tosa.apply_scale %arg0, %arg1, %arg2 {rounding_mode = DOUBLE_ROUND} : (i48, i32, i8) -> i32
  return %res : i32
}
"#,
            custom: r#"module {
  func.func @apply_scale_test_i48(%arg0: i48, %arg1: i32, %arg2: i8) -> i32 {
    %0 = tosa.apply_scale %arg0, %arg1, %arg2 {rounding_mode = DOUBLE_ROUND} : (i48, i32, i8) -> i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i48, i32, i8) -> i32, sym_name = "apply_scale_test_i48"}> ({
  ^bb0(%arg0: i48, %arg1: i32, %arg2: i8):
    %0 = "tosa.apply_scale"(%arg0, %arg1, %arg2) <{rounding_mode = #tosa.rounding_mode<DOUBLE_ROUND>}> : (i48, i32, i8) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_scale_accept_1 {
            input: r#"func.func @apply_scale_test_i64(%arg0 : i64, %arg1 : i32, %arg2 : i8) -> (i32) {




  %res = tosa.apply_scale %arg0, %arg1, %arg2 {rounding_mode = DOUBLE_ROUND} : (i64, i32, i8) -> i32
  return %res : i32
}
"#,
            custom: r#"module {
  func.func @apply_scale_test_i64(%arg0: i64, %arg1: i32, %arg2: i8) -> i32 {
    %0 = tosa.apply_scale %arg0, %arg1, %arg2 {rounding_mode = DOUBLE_ROUND} : (i64, i32, i8) -> i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, i32, i8) -> i32, sym_name = "apply_scale_test_i64"}> ({
  ^bb0(%arg0: i64, %arg1: i32, %arg2: i8):
    %0 = "tosa.apply_scale"(%arg0, %arg1, %arg2) <{rounding_mode = #tosa.rounding_mode<DOUBLE_ROUND>}> : (i64, i32, i8) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_scale_accept_2 {
            input: r#"func.func @apply_scale_test_i32(%arg0 : i32, %arg1 : i32, %arg2 : i8) -> (i32) {






  %res = tosa.apply_scale %arg0, %arg1, %arg2 {rounding_mode = DOUBLE_ROUND} : (i32, i32, i8) -> i32
  return %res : i32
}
"#,
            custom: r#"module {
  func.func @apply_scale_test_i32(%arg0: i32, %arg1: i32, %arg2: i8) -> i32 {
    %0 = tosa.apply_scale %arg0, %arg1, %arg2 {rounding_mode = DOUBLE_ROUND} : (i32, i32, i8) -> i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i8) -> i32, sym_name = "apply_scale_test_i32"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i8):
    %0 = "tosa.apply_scale"(%arg0, %arg1, %arg2) <{rounding_mode = #tosa.rounding_mode<DOUBLE_ROUND>}> : (i32, i32, i8) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
