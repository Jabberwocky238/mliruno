use super::*;

#[mlir::op(
    "arith.extui",
    format = "$in (`nneg` $nonNeg^)? attr-dict `:` type($in) `to` type($out)",
    results(out),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        SameOperandsAndResultShape,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    ods("nonNeg" = C::Unit),
    types(
        "in" = Tp::Or(&[
            Tp::And(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Not(&Tp::Int(
                    Some(0),
                    None
                ))
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::And(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Not(&Tp::Int(
                        Some(0),
                        None
                    ))
                ]))
            ]),
            Tp::And(&[
                Tp::Tensor,
                Tp::Elem(&Tp::And(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Not(&Tp::Int(
                        Some(0),
                        None
                    ))
                ]))
            ])
        ]),
        "out" = Tp::Or(&[
            Tp::And(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Not(&Tp::Int(
                    Some(0),
                    None
                ))
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::And(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Not(&Tp::Int(
                        Some(0),
                        None
                    ))
                ]))
            ]),
            Tp::And(&[
                Tp::Tensor,
                Tp::Elem(&Tp::And(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Not(&Tp::Int(
                        Some(0),
                        None
                    ))
                ]))
            ])
        ])
    )
)]
pub struct ExtUI<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(name = "nonNeg")]
    pub non_neg: bool,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for ExtUI<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, |a, b| crate::cast_int_width(a).zip(crate::cast_int_width(b)).is_some_and(|(a, b)| b > a))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extui_accept_0 {
            input: r#"func.func @arith_extui(%arg0: i32) {
  %extd = arith.extui %arg0 : i32 to i64

  return
}
"#,
            custom: r#"module {
  func.func @arith_extui(%arg0: i32) {
    %0 = arith.extui %arg0 : i32 to i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "arith_extui"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.extui"(%arg0) : (i32) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extui_accept_1 {
            input: r#"func.func @arith_extui_i1_to_i32(%arg0: i1) {
  %idx = arith.extui %arg0 : i1 to i32
  return
}
"#,
            custom: r#"module {
  func.func @arith_extui_i1_to_i32(%arg0: i1) {
    %0 = arith.extui %arg0 : i1 to i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "arith_extui_i1_to_i32"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.extui"(%arg0) : (i1) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extui_accept_2 {
            input: r#"func.func @ops_nneg_not_set(%arg0: i32) {
  %0 = arith.extui %arg0 : i32 to i64
  %1 = arith.uitofp %arg0 : i32 to f32
  return
}
"#,
            custom: r#"module {
  func.func @ops_nneg_not_set(%arg0: i32) {
    %0 = arith.extui %arg0 : i32 to i64
    %1 = arith.uitofp %arg0 : i32 to f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "ops_nneg_not_set"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.extui"(%arg0) : (i32) -> i64
    %1 = "arith.uitofp"(%arg0) : (i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extui_cover_0 {
            input: r#"func.func @test_extui_nneg(%arg0 : i32) -> i64 {
  %0 = arith.extui %arg0 nneg : i32 to i64
  return %0 : i64
}
"#,
            custom: r#"module {
  func.func @test_extui_nneg(%arg0: i32) -> i64 {
    %0 = arith.extui %arg0 nneg : i32 to i64
    return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i64, sym_name = "test_extui_nneg"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.extui"(%arg0) <{nonNeg}> : (i32) -> i64
    "func.return"(%0) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
