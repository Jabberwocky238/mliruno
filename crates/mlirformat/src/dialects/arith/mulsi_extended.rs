use super::*;

#[mlir::op(
    "arith.mulsi_extended",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs)",
    results(
        low,
        high
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        IsCommutative,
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
        "low" = Tp::Or(&[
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
        "high" = Tp::Or(&[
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
    ),
    matches("all of {lhs, rhs, low, high} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "rhs",
            "low",
            "high"
        ]
    ))
)]
pub struct MulSIExtended<'a> {
    #[slot(low)]
    pub lhs: ValueId,
    #[slot(low)]
    pub rhs: ValueId,
    pub low: Type<'a>,
    #[dtype(eq = low)]
    pub high: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mulsi_extended_accept_0 {
            input: r#"func.func @mulsi_extended_scalar(%arg0: i32, %arg1: i32) -> (i32, i32) {
  %low, %high = arith.mulsi_extended %arg0, %arg1 : i32
  return %low, %high : i32, i32
}

func.func @mulsi_extended_vector1d(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> (vector<3xi64>, vector<3xi64>) {
  %low, %high = arith.mulsi_extended %arg0, %arg1 : vector<3xi64>
  return %low, %high : vector<3xi64>, vector<3xi64>
}
"#,
            custom: r#"module {
  func.func @mulsi_extended_scalar(%arg0: i32, %arg1: i32) -> (i32, i32) {
    %low, %high = arith.mulsi_extended %arg0, %arg1 : i32
    return %low, %high : i32, i32
  }
  func.func @mulsi_extended_vector1d(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> (vector<3xi64>, vector<3xi64>) {
    %low, %high = arith.mulsi_extended %arg0, %arg1 : vector<3xi64>
    return %low, %high : vector<3xi64>, vector<3xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (i32, i32), sym_name = "mulsi_extended_scalar"}> ({
  ^bb0(%arg2: i32, %arg3: i32):
    %1:2 = "arith.mulsi_extended"(%arg2, %arg3) : (i32, i32) -> (i32, i32)
    "func.return"(%1#0, %1#1) : (i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> (vector<3xi64>, vector<3xi64>), sym_name = "mulsi_extended_vector1d"}> ({
  ^bb0(%arg0: vector<3xi64>, %arg1: vector<3xi64>):
    %0:2 = "arith.mulsi_extended"(%arg0, %arg1) : (vector<3xi64>, vector<3xi64>) -> (vector<3xi64>, vector<3xi64>)
    "func.return"(%0#0, %0#1) : (vector<3xi64>, vector<3xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
