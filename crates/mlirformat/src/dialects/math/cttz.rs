use super::*;

#[mlir::op(
    "math.cttz",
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
pub struct CountTrailingZerosOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cttz_accept_0 {
            input: r#"func.func @cttz(%arg0 : i32) {
  %0 = math.cttz %arg0 : i32
  func.return
}
"#,
            custom: r#"module {
  func.func @cttz(%arg0: i32) {
    %0 = math.cttz %arg0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "cttz"}> ({
  ^bb0(%arg0: i32):
    %0 = "math.cttz"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cttz_accept_1 {
            input: r#"func.func @cttz_vec(%arg0 : vector<4xi32>) {
  %0 = math.cttz %arg0 : vector<4xi32>
  func.return
}
"#,
            custom: r#"module {
  func.func @cttz_vec(%arg0: vector<4xi32>) {
    %0 = math.cttz %arg0 : vector<4xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>) -> (), sym_name = "cttz_vec"}> ({
  ^bb0(%arg0: vector<4xi32>):
    %0 = "math.cttz"(%arg0) : (vector<4xi32>) -> vector<4xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cttz_accept_2 {
            input: r#"func.func @cttz_0dvector(%arg0 : vector<i32>) {
  %0 = math.cttz %arg0 : vector<i32>
  func.return
}
"#,
            custom: r#"module {
  func.func @cttz_0dvector(%arg0: vector<i32>) {
    %0 = math.cttz %arg0 : vector<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<i32>) -> (), sym_name = "cttz_0dvector"}> ({
  ^bb0(%arg0: vector<i32>):
    %0 = "math.cttz"(%arg0) : (vector<i32>) -> vector<i32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
