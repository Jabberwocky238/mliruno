use super::*;

#[mlir::op(
    "math.ctpop",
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
pub struct CtPopOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ctpop_accept_0 {
            input: r#"func.func @ctpop(%arg0 : i32) {
  %0 = math.ctpop %arg0 : i32
  func.return
}
"#,
            custom: r#"module {
  func.func @ctpop(%arg0: i32) {
    %0 = math.ctpop %arg0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "ctpop"}> ({
  ^bb0(%arg0: i32):
    %0 = "math.ctpop"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ctpop_accept_1 {
            input: r#"func.func @ctpop_vector(%arg0 : vector<3xi32>) {
  %0 = math.ctpop %arg0 : vector<3xi32>
  func.return
}
"#,
            custom: r#"module {
  func.func @ctpop_vector(%arg0: vector<3xi32>) {
    %0 = math.ctpop %arg0 : vector<3xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xi32>) -> (), sym_name = "ctpop_vector"}> ({
  ^bb0(%arg0: vector<3xi32>):
    %0 = "math.ctpop"(%arg0) : (vector<3xi32>) -> vector<3xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ctpop_accept_2 {
            input: r#"func.func @ctpop_scalable_vector(%arg0 : vector<[4]xi32>) -> vector<[4]xi32> {
  %0 = math.ctpop %arg0 : vector<[4]xi32>
  func.return %0 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @ctpop_scalable_vector(%arg0: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = math.ctpop %arg0 : vector<[4]xi32>
    return %0 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "ctpop_scalable_vector"}> ({
  ^bb0(%arg0: vector<[4]xi32>):
    %0 = "math.ctpop"(%arg0) : (vector<[4]xi32>) -> vector<[4]xi32>
    "func.return"(%0) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
