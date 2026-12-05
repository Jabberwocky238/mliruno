use super::*;

#[mlir::op(
    "arith.trunci",
    format = "$in (`overflow` `` $overflowFlags^)? attr-dict `:` type($in) `to` type($out)",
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
    ods("overflowFlags" = C::Dialect("arith.overflow")),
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
pub struct TruncI<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(dialect = "arith.overflow", default = "<none>", name = "overflowFlags")]
    pub overflow_flags: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for TruncI<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, |a, b| crate::cast_int_width(a).zip(crate::cast_int_width(b)).is_some_and(|(a, b)| b < a))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept trunci_accept_0 {
            input: r#"func.func @arith_trunci_to_i1(%arg0: i32) -> i1 {
  %truncd = arith.trunci %arg0 : i32 to i1

  return %truncd : i1
}
"#,
            custom: r#"module {
  func.func @arith_trunci_to_i1(%arg0: i32) -> i1 {
    %0 = arith.trunci %arg0 : i32 to i1
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i1, sym_name = "arith_trunci_to_i1"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.trunci"(%arg0) <{overflowFlags = #arith.overflow<none>}> : (i32) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept trunci_accept_1 {
            input: r#"func.func @fold_trunci(%arg0: i1) -> i1 attributes {} {
  %0 = arith.extui %arg0 : i1 to i8
  %1 = arith.trunci %0 : i8 to i1
  return %1 : i1
}
"#,
            custom: r#"module {
  func.func @fold_trunci(%arg0: i1) -> i1 {
    %0 = arith.extui %arg0 : i1 to i8
    %1 = arith.trunci %0 : i8 to i1
    return %1 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> i1, sym_name = "fold_trunci"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.extui"(%arg0) : (i1) -> i8
    %1 = "arith.trunci"(%0) <{overflowFlags = #arith.overflow<none>}> : (i8) -> i1
    "func.return"(%1) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept trunci_accept_2 {
            input: r#"func.func @fold_trunci(%arg0: i1) -> i2 attributes {} {
  %0 = arith.extui %arg0 : i1 to i8
  %1 = arith.trunci %0 : i8 to i2
  return %1 : i2
}
"#,
            custom: r#"module {
  func.func @fold_trunci(%arg0: i1) -> i2 {
    %0 = arith.extui %arg0 : i1 to i8
    %1 = arith.trunci %0 : i8 to i2
    return %1 : i2
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> i2, sym_name = "fold_trunci"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.extui"(%arg0) : (i1) -> i8
    %1 = "arith.trunci"(%0) <{overflowFlags = #arith.overflow<none>}> : (i8) -> i2
    "func.return"(%1) : (i2) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
