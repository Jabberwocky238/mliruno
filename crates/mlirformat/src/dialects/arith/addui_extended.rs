use super::*;

#[mlir::op(
    "arith.addui_extended",
    format = "$lhs `,` $rhs attr-dict `:` type($sum) `,` type($overflow)",
    results(
        sum,
        overflow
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
        "sum" = Tp::Or(&[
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
        "overflow" = Tp::Or(&[
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ])
    ),
    matches("all of {lhs, rhs, sum} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "rhs",
            "sum"
        ]
    ))
)]
pub struct AddUIExtended<'a> {
    #[slot(sum)]
    pub lhs: ValueId,
    #[slot(sum)]
    pub rhs: ValueId,
    pub sum: Type<'a>,
    pub overflow: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept addui_extended_accept_0 {
            input: r#"func.func @addui_extended_scalar(%arg0: i32, %arg1: i32) -> (i32, i1) {
  %sum, %carry = arith.addui_extended %arg0, %arg1 : i32, i1
  return %sum, %carry : i32, i1
}

func.func @addui_extended_vector1d(%arg0: vector<3xi16>, %arg1: vector<3xi16>) -> (vector<3xi16>, vector<3xi1>) {
  %sum, %carry = arith.addui_extended %arg0, %arg1 : vector<3xi16>, vector<3xi1>
  return %sum, %carry : vector<3xi16>, vector<3xi1>
}
"#,
            custom: r#"module {
  func.func @addui_extended_scalar(%arg0: i32, %arg1: i32) -> (i32, i1) {
    %sum, %overflow = arith.addui_extended %arg0, %arg1 : i32, i1
    return %sum, %overflow : i32, i1
  }
  func.func @addui_extended_vector1d(%arg0: vector<3xi16>, %arg1: vector<3xi16>) -> (vector<3xi16>, vector<3xi1>) {
    %sum, %overflow = arith.addui_extended %arg0, %arg1 : vector<3xi16>, vector<3xi1>
    return %sum, %overflow : vector<3xi16>, vector<3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (i32, i1), sym_name = "addui_extended_scalar"}> ({
  ^bb0(%arg2: i32, %arg3: i32):
    %1:2 = "arith.addui_extended"(%arg2, %arg3) : (i32, i32) -> (i32, i1)
    "func.return"(%1#0, %1#1) : (i32, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi16>, vector<3xi16>) -> (vector<3xi16>, vector<3xi1>), sym_name = "addui_extended_vector1d"}> ({
  ^bb0(%arg0: vector<3xi16>, %arg1: vector<3xi16>):
    %0:2 = "arith.addui_extended"(%arg0, %arg1) : (vector<3xi16>, vector<3xi16>) -> (vector<3xi16>, vector<3xi1>)
    "func.return"(%0#0, %0#1) : (vector<3xi16>, vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
