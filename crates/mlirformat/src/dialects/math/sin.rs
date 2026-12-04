use super::*;

#[mlir::op(
    "math.sin",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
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
    ods("fastmath" = C::Dialect("arith.fastmath")),
    types(
        "operand" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "result" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct SinOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sin_accept_0 {
            input: r#"func.func @trigonometrics(%arg0: f32) {
  %0 = math.sin %arg0 : f32

  %1 = math.cos %arg0 : f32

  %2 = math.tan %arg0 : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @trigonometrics(%arg0: f32) {
    %0 = math.sin %arg0 : f32
    %1 = math.cos %arg0 : f32
    %2 = math.tan %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "trigonometrics"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.sin"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "math.cos"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %2 = "math.tan"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sin_accept_1 {
            input: r#"func.func @sin_fixed(%a: vector<8 x f32>, %rvl: i64) -> vector<8 x f32> {
  %res = math.sin %a : vector<8 x f32>
  return %res : vector<8 x f32>
}
"#,
            custom: r#"module {
  func.func @sin_fixed(%arg0: vector<8xf32>, %arg1: i64) -> vector<8xf32> {
    %0 = math.sin %arg0 : vector<8xf32>
    return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf32>, i64) -> vector<8xf32>, sym_name = "sin_fixed"}> ({
  ^bb0(%arg0: vector<8xf32>, %arg1: i64):
    %0 = "math.sin"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "func.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sin_accept_2 {
            input: r#"func.func @sin(%a: vector<[8] x f32>, %rvl: i64) -> vector<[8] x f32> {
  %res = math.sin %a : vector<[8] x f32>
  return %res : vector<[8] x f32>
}
"#,
            custom: r#"module {
  func.func @sin(%arg0: vector<[8]xf32>, %arg1: i64) -> vector<[8]xf32> {
    %0 = math.sin %arg0 : vector<[8]xf32>
    return %0 : vector<[8]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf32>, i64) -> vector<[8]xf32>, sym_name = "sin"}> ({
  ^bb0(%arg0: vector<[8]xf32>, %arg1: i64):
    %0 = "math.sin"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<[8]xf32>) -> vector<[8]xf32>
    "func.return"(%0) : (vector<[8]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
