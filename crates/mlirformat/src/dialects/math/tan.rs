use super::*;

#[mlir::op(
    "math.tan",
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
pub struct TanOp<'a> {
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
        accept tan_accept_0 {
            input: r#"func.func @tan(%arg: f32) -> f32 {
  %res = math.tan %arg : f32
  return %res : f32
}
"#,
            custom: r#"module {
  func.func @tan(%arg0: f32) -> f32 {
    %0 = math.tan %arg0 : f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "tan"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.tan"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tan_accept_1 {
            input: r#"func.func @vector_tan(%arg: vector<4xf32>) -> vector<4xf32> {
  %res = math.tan %arg : vector<4xf32>
  return %res : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @vector_tan(%arg0: vector<4xf32>) -> vector<4xf32> {
    %0 = math.tan %arg0 : vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "vector_tan"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "math.tan"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tan_accept_2 {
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
    }
}
