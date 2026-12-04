use super::*;

#[mlir::op(
    "math.ctlz",
    format = "$operand attr-dict `:` type($result)",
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
        "operand" = Tp::Or(&[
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
pub struct CountLeadingZerosOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ctlz_accept_0 {
            input: r#"func.func @main(%arg0: i8) {
  %0 = math.ctlz %arg0 : i8
  func.return
}
"#,
            custom: r#"module {
  func.func @main(%arg0: i8) {
    %0 = math.ctlz %arg0 : i8
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i8) -> (), sym_name = "main"}> ({
  ^bb0(%arg0: i8):
    %0 = "math.ctlz"(%arg0) : (i8) -> i8
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ctlz_accept_1 {
            input: r#"func.func @main(%arg0: i32) {
  %0 = math.ctlz %arg0 : i32
  func.return
}
"#,
            custom: r#"module {
  func.func @main(%arg0: i32) {
    %0 = math.ctlz %arg0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "main"}> ({
  ^bb0(%arg0: i32):
    %0 = "math.ctlz"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ctlz_accept_2 {
            input: r#"func.func @ctlz_index(%arg0: index) {
  %0 = math.ctlz %arg0 : index
  func.return
}
"#,
            custom: r#"module {
  func.func @ctlz_index(%arg0: index) {
    %0 = math.ctlz %arg0 : index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "ctlz_index"}> ({
  ^bb0(%arg0: index):
    %0 = "math.ctlz"(%arg0) : (index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
