use super::*;

#[mlir::op(
    "arith.divui",
    format = "$lhs `,` $rhs (`exact` $isExact^)? attr-dict `:` type($result)",
    results(result),
    traits(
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
pub struct DivUI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(name = "isExact")]
    pub is_exact: bool,
    pub result: Type<'a>,
}


impl<'a> crate::ConditionallySpeculatable<'a> for DivUI<'a> {
    /// `DivUIOp::getSpeculatability` (ArithOps.cpp): `X / 0` is UB
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::div_speculatability(ssa, DivUI::rhs(ssa, op), false)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept divui_accept_0 {
            input: r#"func.func @arith_divui_remui(%arg0: i32, %arg1: i32) -> i32 {
  %div = arith.divui %arg0, %arg1 : i32

  %rem = arith.remui %arg0, %arg1 : i32

  return %div : i32
}
"#,
            custom: r#"module {
  func.func @arith_divui_remui(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.divui %arg0, %arg1 : i32
    %1 = arith.remui %arg0, %arg1 : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "arith_divui_remui"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "arith.divui"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "arith.remui"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept divui_accept_1 {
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
        accept divui_accept_2 {
            input: r#"func.func @simple_divi_unsigned() -> (i32, i32, i32) {
  %z = arith.constant 0 : i32
  %0 = arith.constant 6 : i32
  %1 = arith.constant 2 : i32

  %2 = arith.divui %0, %1 : i32

  %3 = arith.constant -2 : i32

  %4 = arith.divui %0, %3 : i32

  %5 = arith.divui %0, %z : i32

  return %2, %4, %5 : i32, i32, i32
}
"#,
            custom: r#"module {
  func.func @simple_divi_unsigned() -> (i32, i32, i32) {
    %c0_i32 = arith.constant 0 : i32
    %c6_i32 = arith.constant 6 : i32
    %c2_i32 = arith.constant 2 : i32
    %0 = arith.divui %c6_i32, %c2_i32 : i32
    %c-2_i32 = arith.constant -2 : i32
    %1 = arith.divui %c6_i32, %c-2_i32 : i32
    %2 = arith.divui %c6_i32, %c0_i32 : i32
    return %0, %1, %2 : i32, i32, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (i32, i32, i32), sym_name = "simple_divi_unsigned"}> ({
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 6 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %3 = "arith.divui"(%1, %2) : (i32, i32) -> i32
    %4 = "arith.constant"() <{value = -2 : i32}> : () -> i32
    %5 = "arith.divui"(%1, %4) : (i32, i32) -> i32
    %6 = "arith.divui"(%1, %0) : (i32, i32) -> i32
    "func.return"(%3, %5, %6) : (i32, i32, i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
