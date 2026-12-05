use super::*;

#[mlir::op(
    "arith.extsi",
    format = "$in attr-dict `:` type($in) `to` type($out)",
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
pub struct ExtSI<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for ExtSI<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, |a, b| crate::cast_int_width(a).zip(crate::cast_int_width(b)).is_some_and(|(a, b)| b > a))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extsi_accept_0 {
            input: r#"func.func @arith_extsi(%arg0: i32) {
  %extd = arith.extsi %arg0 : i32 to i64

  return
}
"#,
            custom: r#"module {
  func.func @arith_extsi(%arg0: i32) {
    %0 = arith.extsi %arg0 : i32 to i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "arith_extsi"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.extsi"(%arg0) : (i32) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extsi_accept_1 {
            input: r#"func.func @integer_extension_and_truncation(%arg0 : i3) {
  %0 = arith.extsi %arg0 : i3 to i6
  %1 = arith.extui %arg0 : i3 to i6
   %2 = arith.trunci %arg0 : i3 to i2
  return
}
"#,
            custom: r#"module {
  func.func @integer_extension_and_truncation(%arg0: i3) {
    %0 = arith.extsi %arg0 : i3 to i6
    %1 = arith.extui %arg0 : i3 to i6
    %2 = arith.trunci %arg0 : i3 to i2
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i3) -> (), sym_name = "integer_extension_and_truncation"}> ({
  ^bb0(%arg0: i3):
    %0 = "arith.extsi"(%arg0) : (i3) -> i6
    %1 = "arith.extui"(%arg0) : (i3) -> i6
    %2 = "arith.trunci"(%arg0) <{overflowFlags = #arith.overflow<none>}> : (i3) -> i2
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extsi_accept_2 {
            input: r#"func.func @broadcast_scalar_extsi(%a : i8) -> vector<2x4xi32> {
  %b = vector.broadcast %a : i8 to vector<2x4xi8>
  %r = arith.extsi %b : vector<2x4xi8> to vector<2x4xi32>
  return %r : vector<2x4xi32>
}
"#,
            custom: r#"module {
  func.func @broadcast_scalar_extsi(%arg0: i8) -> vector<2x4xi32> {
    %0 = vector.broadcast %arg0 : i8 to vector<2x4xi8>
    %1 = arith.extsi %0 : vector<2x4xi8> to vector<2x4xi32>
    return %1 : vector<2x4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i8) -> vector<2x4xi32>, sym_name = "broadcast_scalar_extsi"}> ({
  ^bb0(%arg0: i8):
    %0 = "vector.broadcast"(%arg0) : (i8) -> vector<2x4xi8>
    %1 = "arith.extsi"(%0) : (vector<2x4xi8>) -> vector<2x4xi32>
    "func.return"(%1) : (vector<2x4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
