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
