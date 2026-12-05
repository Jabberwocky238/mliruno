use super::*;

#[mlir::op(
    "arith.ceildivui",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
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
pub struct CeilDivUI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}


impl<'a> crate::ConditionallySpeculatable<'a> for CeilDivUI<'a> {
    /// `CeilDivUIOp::getSpeculatability` (ArithOps.cpp): `X / 0` is UB
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::div_speculatability(ssa, CeilDivUI::rhs(ssa, op), false)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ceildivui_accept_0 {
            input: r#"func.func @ceildivsi(%arg0 : i64, %arg1 : i64) -> i64 {
  %0 = arith.ceildivsi %arg0, %arg1 : i64
  return %0: i64
}

func.func @ceildivui(%arg0 : i32) -> i32 {
  %0 = arith.ceildivui %arg0, %arg0 : i32
  return %0: i32
}
"#,
            custom: r#"module {
  func.func @ceildivsi(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.ceildivsi %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @ceildivui(%arg0: i32) -> i32 {
    %0 = arith.ceildivui %arg0, %arg0 : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "ceildivsi"}> ({
  ^bb0(%arg1: i64, %arg2: i64):
    %1 = "arith.ceildivsi"(%arg1, %arg2) : (i64, i64) -> i64
    "func.return"(%1) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "ceildivui"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.ceildivui"(%arg0, %arg0) : (i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ceildivui_accept_1 {
            input: r#"func.func @arith.ceildivui_by_one(%arg0: i32) -> (i32) {
  %c1 = arith.constant 1 : i32
  %res = arith.ceildivui %arg0, %c1 : i32
  return %res : i32
}

func.func @tensor_arith.ceildivui_by_one(%arg0: tensor<4x5xi32>) -> tensor<4x5xi32> {
  %c1 = arith.constant dense<1> : tensor<4x5xi32>
  %res = arith.ceildivui %arg0, %c1 : tensor<4x5xi32>
  return %res : tensor<4x5xi32>
}
"#,
            custom: r#"module {
  func.func @arith.ceildivui_by_one(%arg0: i32) -> i32 {
    %c1_i32 = arith.constant 1 : i32
    %0 = arith.ceildivui %arg0, %c1_i32 : i32
    return %0 : i32
  }
  func.func @tensor_arith.ceildivui_by_one(%arg0: tensor<4x5xi32>) -> tensor<4x5xi32> {
    %cst = arith.constant dense<1> : tensor<4x5xi32>
    %0 = arith.ceildivui %arg0, %cst : tensor<4x5xi32>
    return %0 : tensor<4x5xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "arith.ceildivui_by_one"}> ({
  ^bb0(%arg1: i32):
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.ceildivui"(%arg1, %2) : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x5xi32>) -> tensor<4x5xi32>, sym_name = "tensor_arith.ceildivui_by_one"}> ({
  ^bb0(%arg0: tensor<4x5xi32>):
    %0 = "arith.constant"() <{value = dense<1> : tensor<4x5xi32>}> : () -> tensor<4x5xi32>
    %1 = "arith.ceildivui"(%arg0, %0) : (tensor<4x5xi32>, tensor<4x5xi32>) -> tensor<4x5xi32>
    "func.return"(%1) : (tensor<4x5xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ceildivui_accept_2 {
            input: r#"func.func @simple_arith.ceildivui() -> (i32, i32, i32, i32, i32) {
  %z = arith.constant 0 : i32
  %0 = arith.constant 7 : i32
  %1 = arith.constant 2 : i32

  %2 = arith.ceildivui %0, %1 : i32

  %3 = arith.constant -2 : i32

  %4 = arith.ceildivui %0, %3 : i32

  %5 = arith.constant -8 : i32

  %6 = arith.ceildivui %5, %1 : i32

  %7 = arith.constant -15 : i32

  %8 = arith.ceildivui %7, %3 : i32

  %9 = arith.ceildivui %0, %z : i32

  return %2, %4, %6, %8, %9 : i32, i32, i32, i32, i32
}
"#,
            custom: r#"module {
  func.func @simple_arith.ceildivui() -> (i32, i32, i32, i32, i32) {
    %c0_i32 = arith.constant 0 : i32
    %c7_i32 = arith.constant 7 : i32
    %c2_i32 = arith.constant 2 : i32
    %0 = arith.ceildivui %c7_i32, %c2_i32 : i32
    %c-2_i32 = arith.constant -2 : i32
    %1 = arith.ceildivui %c7_i32, %c-2_i32 : i32
    %c-8_i32 = arith.constant -8 : i32
    %2 = arith.ceildivui %c-8_i32, %c2_i32 : i32
    %c-15_i32 = arith.constant -15 : i32
    %3 = arith.ceildivui %c-15_i32, %c-2_i32 : i32
    %4 = arith.ceildivui %c7_i32, %c0_i32 : i32
    return %0, %1, %2, %3, %4 : i32, i32, i32, i32, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (i32, i32, i32, i32, i32), sym_name = "simple_arith.ceildivui"}> ({
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %3 = "arith.ceildivui"(%1, %2) : (i32, i32) -> i32
    %4 = "arith.constant"() <{value = -2 : i32}> : () -> i32
    %5 = "arith.ceildivui"(%1, %4) : (i32, i32) -> i32
    %6 = "arith.constant"() <{value = -8 : i32}> : () -> i32
    %7 = "arith.ceildivui"(%6, %2) : (i32, i32) -> i32
    %8 = "arith.constant"() <{value = -15 : i32}> : () -> i32
    %9 = "arith.ceildivui"(%8, %4) : (i32, i32) -> i32
    %10 = "arith.ceildivui"(%1, %0) : (i32, i32) -> i32
    "func.return"(%3, %5, %7, %9, %10) : (i32, i32, i32, i32, i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
