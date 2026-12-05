use super::*;

#[mlir::op(
    "arith.ceildivsi",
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
pub struct CeilDivSI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}


impl<'a> crate::ConditionallySpeculatable<'a> for CeilDivSI<'a> {
    /// `CeilDivSIOp::getSpeculatability` (ArithOps.cpp): `X / 0` and `INT_MIN / -1` are UB
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::div_speculatability(ssa, CeilDivSI::rhs(ssa, op), true)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ceildivsi_accept_0 {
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
        accept ceildivsi_accept_1 {
            input: r#"func.func @arith.ceildivsi_by_one(%arg0: i32) -> (i32) {
  %c1 = arith.constant 1 : i32
  %res = arith.ceildivsi %arg0, %c1 : i32
  return %res : i32
}

func.func @tensor_arith.ceildivsi_by_one(%arg0: tensor<4x5xi32>) -> tensor<4x5xi32> {
  %c1 = arith.constant dense<1> : tensor<4x5xi32>
  %res = arith.ceildivsi %arg0, %c1 : tensor<4x5xi32>
  return %res : tensor<4x5xi32>
}
"#,
            custom: r#"module {
  func.func @arith.ceildivsi_by_one(%arg0: i32) -> i32 {
    %c1_i32 = arith.constant 1 : i32
    %0 = arith.ceildivsi %arg0, %c1_i32 : i32
    return %0 : i32
  }
  func.func @tensor_arith.ceildivsi_by_one(%arg0: tensor<4x5xi32>) -> tensor<4x5xi32> {
    %cst = arith.constant dense<1> : tensor<4x5xi32>
    %0 = arith.ceildivsi %arg0, %cst : tensor<4x5xi32>
    return %0 : tensor<4x5xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "arith.ceildivsi_by_one"}> ({
  ^bb0(%arg1: i32):
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.ceildivsi"(%arg1, %2) : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x5xi32>) -> tensor<4x5xi32>, sym_name = "tensor_arith.ceildivsi_by_one"}> ({
  ^bb0(%arg0: tensor<4x5xi32>):
    %0 = "arith.constant"() <{value = dense<1> : tensor<4x5xi32>}> : () -> tensor<4x5xi32>
    %1 = "arith.ceildivsi"(%arg0, %0) : (tensor<4x5xi32>, tensor<4x5xi32>) -> tensor<4x5xi32>
    "func.return"(%1) : (tensor<4x5xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ceildivsi_accept_2 {
            input: r#"func.func @simple_arith.ceildivsi_overflow() -> (i8, i16, i32) {



  %0 = arith.constant 7 : i8
  %min_int_i8 = arith.constant -128 : i8
  %2 = arith.ceildivsi %min_int_i8, %0 : i8

  %3 = arith.constant 7 : i16
  %min_int_i16 = arith.constant -32768 : i16
  %5 = arith.ceildivsi %min_int_i16, %3 : i16

  %6 = arith.constant 7 : i32
  %min_int_i32 = arith.constant -2147483648 : i32
  %8 = arith.ceildivsi %min_int_i32, %6 : i32

  return %2, %5, %8 : i8, i16, i32
}
"#,
            custom: r#"module {
  func.func @simple_arith.ceildivsi_overflow() -> (i8, i16, i32) {
    %c7_i8 = arith.constant 7 : i8
    %c-128_i8 = arith.constant -128 : i8
    %0 = arith.ceildivsi %c-128_i8, %c7_i8 : i8
    %c7_i16 = arith.constant 7 : i16
    %c-32768_i16 = arith.constant -32768 : i16
    %1 = arith.ceildivsi %c-32768_i16, %c7_i16 : i16
    %c7_i32 = arith.constant 7 : i32
    %c-2147483648_i32 = arith.constant -2147483648 : i32
    %2 = arith.ceildivsi %c-2147483648_i32, %c7_i32 : i32
    return %0, %1, %2 : i8, i16, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (i8, i16, i32), sym_name = "simple_arith.ceildivsi_overflow"}> ({
    %0 = "arith.constant"() <{value = 7 : i8}> : () -> i8
    %1 = "arith.constant"() <{value = -128 : i8}> : () -> i8
    %2 = "arith.ceildivsi"(%1, %0) : (i8, i8) -> i8
    %3 = "arith.constant"() <{value = 7 : i16}> : () -> i16
    %4 = "arith.constant"() <{value = -32768 : i16}> : () -> i16
    %5 = "arith.ceildivsi"(%4, %3) : (i16, i16) -> i16
    %6 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %7 = "arith.constant"() <{value = -2147483648 : i32}> : () -> i32
    %8 = "arith.ceildivsi"(%7, %6) : (i32, i32) -> i32
    "func.return"(%2, %5, %8) : (i8, i16, i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
