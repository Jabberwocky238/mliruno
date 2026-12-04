use super::*;

#[mlir::op(
    "math.ipowi",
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
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Index,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Index
            ]))
        ]),
        "rhs" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Index,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Index
            ]))
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Index,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Index
            ]))
        ])
    )
)]
pub struct IPowIOp<'a> {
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
        accept ipowi_accept_0 {
            input: r#"func.func @ipowi(%arg0: i8, %arg1: i8) {
  %0 = math.ipowi %arg0, %arg1 : i8
  func.return
}
"#,
            custom: r#"module {
  func.func @ipowi(%arg0: i8, %arg1: i8) {
    %0 = math.ipowi %arg0, %arg1 : i8
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i8, i8) -> (), sym_name = "ipowi"}> ({
  ^bb0(%arg0: i8, %arg1: i8):
    %0 = "math.ipowi"(%arg0, %arg1) : (i8, i8) -> i8
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ipowi_accept_1 {
            input: r#"func.func @ipowi(%arg0: i64, %arg1: i64) {
  %0 = math.ipowi %arg0, %arg1 : i64
  func.return
}
"#,
            custom: r#"module {
  func.func @ipowi(%arg0: i64, %arg1: i64) {
    %0 = math.ipowi %arg0, %arg1 : i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, i64) -> (), sym_name = "ipowi"}> ({
  ^bb0(%arg0: i64, %arg1: i64):
    %0 = "math.ipowi"(%arg0, %arg1) : (i64, i64) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ipowi_accept_2 {
            input: r#"func.func @ipowi_index(%arg0: index, %arg1: index) {
  %0 = math.ipowi %arg0, %arg1 : index
  func.return
}
"#,
            custom: r#"module {
  func.func @ipowi_index(%arg0: index, %arg1: index) {
    %0 = math.ipowi %arg0, %arg1 : index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "ipowi_index"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "math.ipowi"(%arg0, %arg1) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
