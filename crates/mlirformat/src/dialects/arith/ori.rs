use super::*;

#[mlir::op(
    "arith.ori",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        IsCommutative,
        IsIdempotent,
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
pub struct OrI<'a> {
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
        accept ori_accept_0 {
            input: r#"func.func @arith_bitwise(%arg0: i32, %arg1: i32) {
  %0 = arith.andi %arg0, %arg1 : i32
  %1 = arith.ori %arg0, %arg1 : i32
  %2 = arith.xori %arg0, %arg1 : i32

  return
}
"#,
            custom: r#"module {
  func.func @arith_bitwise(%arg0: i32, %arg1: i32) {
    %0 = arith.andi %arg0, %arg1 : i32
    %1 = arith.ori %arg0, %arg1 : i32
    %2 = arith.xori %arg0, %arg1 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "arith_bitwise"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "arith.andi"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "arith.ori"(%arg0, %arg1) : (i32, i32) -> i32
    %2 = "arith.xori"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ori_accept_1 {
            input: r#"func.func @arith_bitwise_bool(%arg0: i1, %arg1: i1) {
  %0 = arith.andi %arg0, %arg1 : i1
  %1 = arith.ori %arg0, %arg1 : i1
  %2 = arith.xori %arg0, %arg1 : i1
  
  return
}
"#,
            custom: r#"module {
  func.func @arith_bitwise_bool(%arg0: i1, %arg1: i1) {
    %0 = arith.andi %arg0, %arg1 : i1
    %1 = arith.ori %arg0, %arg1 : i1
    %2 = arith.xori %arg0, %arg1 : i1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, i1) -> (), sym_name = "arith_bitwise_bool"}> ({
  ^bb0(%arg0: i1, %arg1: i1):
    %0 = "arith.andi"(%arg0, %arg1) : (i1, i1) -> i1
    %1 = "arith.ori"(%arg0, %arg1) : (i1, i1) -> i1
    %2 = "arith.xori"(%arg0, %arg1) : (i1, i1) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ori_accept_2 {
            input: r#"func.func @orOfOrConstant(%arg0: i32) -> i32 {
  %c12 = arith.constant 12 : i32
  %c10 = arith.constant 10 : i32
  %o1 = arith.ori %arg0, %c12 : i32
  %o2 = arith.ori %o1, %c10 : i32
  return %o2 : i32
}
"#,
            custom: r#"module {
  func.func @orOfOrConstant(%arg0: i32) -> i32 {
    %c12_i32 = arith.constant 12 : i32
    %c10_i32 = arith.constant 10 : i32
    %0 = arith.ori %arg0, %c12_i32 : i32
    %1 = arith.ori %0, %c10_i32 : i32
    return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "orOfOrConstant"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 12 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %2 = "arith.ori"(%arg0, %0) : (i32, i32) -> i32
    %3 = "arith.ori"(%2, %1) : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
