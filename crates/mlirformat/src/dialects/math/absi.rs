use super::*;

#[mlir::op(
    "math.absi",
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
pub struct AbsIOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept absi_accept_0 {
            input: r#"func.func @absi(%arg0: i32) -> i32 {
  %0 = math.absi %arg0 : i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @absi(%arg0: i32) -> i32 {
    %0 = math.absi %arg0 : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "absi"}> ({
  ^bb0(%arg0: i32):
    %0 = "math.absi"(%arg0) : (i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept absi_accept_1 {
            input: r#"func.func @absi_0dvector(%arg0 : vector<i32>) {
  %0 = math.absi %arg0 : vector<i32>
  func.return
}
"#,
            custom: r#"module {
  func.func @absi_0dvector(%arg0: vector<i32>) {
    %0 = math.absi %arg0 : vector<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<i32>) -> (), sym_name = "absi_0dvector"}> ({
  ^bb0(%arg0: vector<i32>):
    %0 = "math.absi"(%arg0) : (vector<i32>) -> vector<i32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept absi_accept_2 {
            input: r#"func.func @absi_2dvector(%arg0 : vector<4x3xi32>) {
  %0 = math.absi %arg0 : vector<4x3xi32>
  func.return
}
"#,
            custom: r#"module {
  func.func @absi_2dvector(%arg0: vector<4x3xi32>) {
    %0 = math.absi %arg0 : vector<4x3xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4x3xi32>) -> (), sym_name = "absi_2dvector"}> ({
  ^bb0(%arg0: vector<4x3xi32>):
    %0 = "math.absi"(%arg0) : (vector<4x3xi32>) -> vector<4x3xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
