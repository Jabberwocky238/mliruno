use super::*;

#[mlir::op(
    "arith.muli",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        IsCommutative,
        SameOperandsAndResultType,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    ods("overflowFlags" = C::Dialect("arith.overflow")),
    types(
        "lhs" = Tp::Or(&[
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
            Tp::Index,
            Tp::Elem(&Tp::Or(&[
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
                Tp::Index
            ]))
        ]),
        "rhs" = Tp::Or(&[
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
            Tp::Index,
            Tp::Elem(&Tp::Or(&[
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
                Tp::Index
            ]))
        ]),
        "result" = Tp::Or(&[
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
            Tp::Index,
            Tp::Elem(&Tp::Or(&[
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
                Tp::Index
            ]))
        ])
    )
)]
pub struct MulI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(name = "overflowFlags", dialect = "arith.overflow", default = "<none>")]
    pub overflow_flags: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept muli_accept_0 {
            input: r#"func.func @muli_scalar(%a : i1024, %b : i1024) -> i1024 {
    %m = arith.muli %a, %b : i1024
    return %m : i1024
}
"#,
            custom: r#"module {
  func.func @muli_scalar(%arg0: i1024, %arg1: i1024) -> i1024 {
    %0 = arith.muli %arg0, %arg1 : i1024
    return %0 : i1024
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1024, i1024) -> i1024, sym_name = "muli_scalar"}> ({
  ^bb0(%arg0: i1024, %arg1: i1024):
    %0 = "arith.muli"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i1024, i1024) -> i1024
    "func.return"(%0) : (i1024) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept muli_accept_1 {
            input: r#"func.func @muli() -> i32 {
  %0 = arith.constant 4 : i32
  %1 = arith.constant 2 : i32

  %2 = arith.muli %0, %1 : i32

  return %2 : i32
}
"#,
            custom: r#"module {
  func.func @muli() -> i32 {
    %c4_i32 = arith.constant 4 : i32
    %c2_i32 = arith.constant 2 : i32
    %0 = arith.muli %c4_i32, %c2_i32 : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "muli"}> ({
    %0 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %2 = "arith.muli"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "func.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept muli_accept_2 {
            input: r#"func.func @arith_integer_ops(%arg0: i32, %arg1: i32) {
  %0 = arith.addi %arg0, %arg1 : i32
  %1 = arith.subi %arg0, %arg1 : i32
  %2 = arith.muli %arg0, %arg1 : i32

  return
}
"#,
            custom: r#"module {
  func.func @arith_integer_ops(%arg0: i32, %arg1: i32) {
    %0 = arith.addi %arg0, %arg1 : i32
    %1 = arith.subi %arg0, %arg1 : i32
    %2 = arith.muli %arg0, %arg1 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "arith_integer_ops"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "arith.addi"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %1 = "arith.subi"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %2 = "arith.muli"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
