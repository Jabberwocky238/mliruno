use super::*;

#[mlir::op(
    "arith.shrui",
    format = "$lhs `,` $rhs (`exact` $isExact^)? attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        SameOperandsAndResultType,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    ods("isExact" = C::Unit),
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
pub struct ShRUI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(name = "isExact")]
    pub is_exact: bool,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shrui_accept_0 {
            input: r#"func.func @arith_shift_right(%arg0: i32, %arg1: i32) {
  %2 = arith.shrui %arg0, %arg1 : i32

  %3 = arith.shrsi %arg0, %arg1 : i32

  return
}
"#,
            custom: r#"module {
  func.func @arith_shift_right(%arg0: i32, %arg1: i32) {
    %0 = arith.shrui %arg0, %arg1 : i32
    %1 = arith.shrsi %arg0, %arg1 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "arith_shift_right"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "arith.shrui"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "arith.shrsi"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shrui_accept_1 {
            input: r#"func.func @arith_shift_right_index(%amount: i32) {
  %arg0 = "arith.constant"() {value = 42 : index} : () -> (index)
  %arg1 = arith.index_cast %amount : i32 to index

  %2 = arith.shrui %arg0, %arg1 : index

  %3 = arith.shrsi %arg0, %arg1 : index

  return
}
"#,
            custom: r#"module {
  func.func @arith_shift_right_index(%arg0: i32) {
    %c42 = arith.constant 42 : index
    %0 = arith.index_cast %arg0 : i32 to index
    %1 = arith.shrui %c42, %0 : index
    %2 = arith.shrsi %c42, %0 : index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "arith_shift_right_index"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 42 : index}> : () -> index
    %1 = "arith.index_cast"(%arg0) : (i32) -> index
    %2 = "arith.shrui"(%0, %1) : (index, index) -> index
    %3 = "arith.shrsi"(%0, %1) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shrui_accept_2 {
            input: r#"func.func @ops_supporting_exact(i32, i32) {
^bb0(%arg0: i32, %arg1: i32):
  %0 = arith.shrsi %arg0, %arg1 exact : i32
  %1 = arith.shrui %arg0, %arg1 exact : i32
  %2 = arith.divsi %arg0, %arg1 exact : i32
  %3 = arith.divui %arg0, %arg1 exact : i32
  return
}
"#,
            custom: r#"module {
  func.func @ops_supporting_exact(%arg0: i32, %arg1: i32) {
    %0 = arith.shrsi %arg0, %arg1 exact : i32
    %1 = arith.shrui %arg0, %arg1 exact : i32
    %2 = arith.divsi %arg0, %arg1 exact : i32
    %3 = arith.divui %arg0, %arg1 exact : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "ops_supporting_exact"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "arith.shrsi"(%arg0, %arg1) <{isExact}> : (i32, i32) -> i32
    %1 = "arith.shrui"(%arg0, %arg1) <{isExact}> : (i32, i32) -> i32
    %2 = "arith.divsi"(%arg0, %arg1) <{isExact}> : (i32, i32) -> i32
    %3 = "arith.divui"(%arg0, %arg1) <{isExact}> : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
