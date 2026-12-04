use super::*;

#[mlir::op(
    "arith.floordivsi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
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
pub struct FloorDivSI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept floordivsi_accept_0 {
            input: r#"func.func @floordivsi(%arg0 : i32, %arg1 : i32) -> i32 {
  %0 = arith.floordivsi %arg0, %arg1 : i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @floordivsi(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.floordivsi %arg0, %arg1 : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "floordivsi"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "arith.floordivsi"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept floordivsi_accept_1 {
            input: r#"func.func @simple_arith.floordivsi() -> (i32, i32, i32, i32, i32) {
  %z = arith.constant 0 : i32
  %0 = arith.constant 7 : i32
  %1 = arith.constant 2 : i32

  %2 = arith.floordivsi %0, %1 : i32

  %3 = arith.constant -2 : i32

  %4 = arith.floordivsi %0, %3 : i32

  %5 = arith.constant -9 : i32

  %6 = arith.floordivsi %5, %1 : i32

  %7 = arith.constant -13 : i32

  %8 = arith.floordivsi %7, %3 : i32

  %9 = arith.floordivsi %0, %z : i32

  return %2, %4, %6, %8, %9 : i32, i32, i32, i32, i32
}
"#,
            custom: r#"module {
  func.func @simple_arith.floordivsi() -> (i32, i32, i32, i32, i32) {
    %c0_i32 = arith.constant 0 : i32
    %c7_i32 = arith.constant 7 : i32
    %c2_i32 = arith.constant 2 : i32
    %0 = arith.floordivsi %c7_i32, %c2_i32 : i32
    %c-2_i32 = arith.constant -2 : i32
    %1 = arith.floordivsi %c7_i32, %c-2_i32 : i32
    %c-9_i32 = arith.constant -9 : i32
    %2 = arith.floordivsi %c-9_i32, %c2_i32 : i32
    %c-13_i32 = arith.constant -13 : i32
    %3 = arith.floordivsi %c-13_i32, %c-2_i32 : i32
    %4 = arith.floordivsi %c7_i32, %c0_i32 : i32
    return %0, %1, %2, %3, %4 : i32, i32, i32, i32, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (i32, i32, i32, i32, i32), sym_name = "simple_arith.floordivsi"}> ({
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %3 = "arith.floordivsi"(%1, %2) : (i32, i32) -> i32
    %4 = "arith.constant"() <{value = -2 : i32}> : () -> i32
    %5 = "arith.floordivsi"(%1, %4) : (i32, i32) -> i32
    %6 = "arith.constant"() <{value = -9 : i32}> : () -> i32
    %7 = "arith.floordivsi"(%6, %2) : (i32, i32) -> i32
    %8 = "arith.constant"() <{value = -13 : i32}> : () -> i32
    %9 = "arith.floordivsi"(%8, %4) : (i32, i32) -> i32
    %10 = "arith.floordivsi"(%1, %0) : (i32, i32) -> i32
    "func.return"(%3, %5, %7, %9, %10) : (i32, i32, i32, i32, i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept floordivsi_accept_2 {
            input: r#"func.func @arith.floordivsi_by_one(%arg0: i32) -> (i32) {
  %c1 = arith.constant 1 : i32
  %res = arith.floordivsi %arg0, %c1 : i32
  return %res : i32
}

func.func @tensor_arith.floordivsi_by_one(%arg0: tensor<4x5xi32>) -> tensor<4x5xi32> {
  %c1 = arith.constant dense<1> : tensor<4x5xi32>
  %res = arith.floordivsi %arg0, %c1 : tensor<4x5xi32>
  return %res : tensor<4x5xi32>
}

func.func @arith.floordivsi_by_one_overflow() -> i64 {
  %neg_one = arith.constant -1 : i64
  %min_int = arith.constant -9223372036854775808 : i64
  %poision = arith.floordivsi %min_int, %neg_one : i64
  return %poision : i64
}
"#,
            custom: r#"module {
  func.func @arith.floordivsi_by_one(%arg0: i32) -> i32 {
    %c1_i32 = arith.constant 1 : i32
    %0 = arith.floordivsi %arg0, %c1_i32 : i32
    return %0 : i32
  }
  func.func @tensor_arith.floordivsi_by_one(%arg0: tensor<4x5xi32>) -> tensor<4x5xi32> {
    %cst = arith.constant dense<1> : tensor<4x5xi32>
    %0 = arith.floordivsi %arg0, %cst : tensor<4x5xi32>
    return %0 : tensor<4x5xi32>
  }
  func.func @arith.floordivsi_by_one_overflow() -> i64 {
    %c-1_i64 = arith.constant -1 : i64
    %c-9223372036854775808_i64 = arith.constant -9223372036854775808 : i64
    %0 = arith.floordivsi %c-9223372036854775808_i64, %c-1_i64 : i64
    return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "arith.floordivsi_by_one"}> ({
  ^bb0(%arg1: i32):
    %5 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %6 = "arith.floordivsi"(%arg1, %5) : (i32, i32) -> i32
    "func.return"(%6) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x5xi32>) -> tensor<4x5xi32>, sym_name = "tensor_arith.floordivsi_by_one"}> ({
  ^bb0(%arg0: tensor<4x5xi32>):
    %3 = "arith.constant"() <{value = dense<1> : tensor<4x5xi32>}> : () -> tensor<4x5xi32>
    %4 = "arith.floordivsi"(%arg0, %3) : (tensor<4x5xi32>, tensor<4x5xi32>) -> tensor<4x5xi32>
    "func.return"(%4) : (tensor<4x5xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "arith.floordivsi_by_one_overflow"}> ({
    %0 = "arith.constant"() <{value = -1 : i64}> : () -> i64
    %1 = "arith.constant"() <{value = -9223372036854775808 : i64}> : () -> i64
    %2 = "arith.floordivsi"(%1, %0) : (i64, i64) -> i64
    "func.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
