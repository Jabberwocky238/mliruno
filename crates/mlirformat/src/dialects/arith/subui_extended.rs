use super::*;

#[mlir::op(
    "arith.subui_extended",
    format = "$lhs `,` $rhs attr-dict `:` type($diff) `,` type($borrow)",
    results(
        diff,
        borrow
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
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
        "diff" = Tp::Or(&[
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
        "borrow" = Tp::Or(&[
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
    matches("all of {lhs, rhs, diff} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "rhs",
            "diff"
        ]
    ))
)]
pub struct SubUIExtended<'a> {
    #[slot(diff)]
    pub lhs: ValueId,
    #[slot(diff)]
    pub rhs: ValueId,
    pub diff: Type<'a>,
    pub borrow: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subui_extended_accept_0 {
            input: r#"func.func @subui_extended_scalar(%arg0: i32, %arg1: i32) -> (i32, i1) {
  %diff, %borrow = arith.subui_extended %arg0, %arg1 : i32, i1
  return %diff, %borrow : i32, i1
}

func.func @subui_extended_vector1d(%arg0: vector<3xi16>, %arg1: vector<3xi16>) -> (vector<3xi16>, vector<3xi1>) {
  %diff, %borrow = arith.subui_extended %arg0, %arg1 : vector<3xi16>, vector<3xi1>
  return %diff, %borrow : vector<3xi16>, vector<3xi1>
}
"#,
            custom: r#"module {
  func.func @subui_extended_scalar(%arg0: i32, %arg1: i32) -> (i32, i1) {
    %diff, %borrow = arith.subui_extended %arg0, %arg1 : i32, i1
    return %diff, %borrow : i32, i1
  }
  func.func @subui_extended_vector1d(%arg0: vector<3xi16>, %arg1: vector<3xi16>) -> (vector<3xi16>, vector<3xi1>) {
    %diff, %borrow = arith.subui_extended %arg0, %arg1 : vector<3xi16>, vector<3xi1>
    return %diff, %borrow : vector<3xi16>, vector<3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (i32, i1), sym_name = "subui_extended_scalar"}> ({
  ^bb0(%arg2: i32, %arg3: i32):
    %1:2 = "arith.subui_extended"(%arg2, %arg3) : (i32, i32) -> (i32, i1)
    "func.return"(%1#0, %1#1) : (i32, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi16>, vector<3xi16>) -> (vector<3xi16>, vector<3xi1>), sym_name = "subui_extended_vector1d"}> ({
  ^bb0(%arg0: vector<3xi16>, %arg1: vector<3xi16>):
    %0:2 = "arith.subui_extended"(%arg0, %arg1) : (vector<3xi16>, vector<3xi16>) -> (vector<3xi16>, vector<3xi1>)
    "func.return"(%0#0, %0#1) : (vector<3xi16>, vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
