use super::*;

#[mlir::op(
    "math.acos",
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
pub struct AcosOp<'a> {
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
        accept acos_accept_0 {
            input: r#"func.func @inverse_trigonometrics(%arg0: f32) {
  %0 = math.asin %arg0 : f32

  %1 = math.acos %arg0 : f32

  %2 = math.atan %arg0 : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @inverse_trigonometrics(%arg0: f32) {
    %0 = math.asin %arg0 : f32
    %1 = math.acos %arg0 : f32
    %2 = math.atan %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "inverse_trigonometrics"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.asin"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "math.acos"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %2 = "math.atan"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acos_accept_1 {
            input: r#"func.func @inverse_trigonometrics_vector(%arg0: vector<4xf32>) {
  %0 = math.asin %arg0 : vector<4xf32>

  %1 = math.acos %arg0 : vector<4xf32>

  %2 = math.atan %arg0 : vector<4xf32>
  func.return
}
"#,
            custom: r#"module {
  func.func @inverse_trigonometrics_vector(%arg0: vector<4xf32>) {
    %0 = math.asin %arg0 : vector<4xf32>
    %1 = math.acos %arg0 : vector<4xf32>
    %2 = math.atan %arg0 : vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> (), sym_name = "inverse_trigonometrics_vector"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "math.asin"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    %1 = "math.acos"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    %2 = "math.atan"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acos_accept_2 {
            input: r#"func.func @inverse_trigonometrics_fmf(%arg0: f32) {
  %0 = math.asin %arg0 fastmath<fast> : f32

  %1 = math.acos %arg0 fastmath<fast> : f32

  %2 = math.atan %arg0 fastmath<fast> : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @inverse_trigonometrics_fmf(%arg0: f32) {
    %0 = math.asin %arg0 fastmath<fast> : f32
    %1 = math.acos %arg0 fastmath<fast> : f32
    %2 = math.atan %arg0 fastmath<fast> : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "inverse_trigonometrics_fmf"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.asin"(%arg0) <{fastmath = #arith.fastmath<fast>}> : (f32) -> f32
    %1 = "math.acos"(%arg0) <{fastmath = #arith.fastmath<fast>}> : (f32) -> f32
    %2 = "math.atan"(%arg0) <{fastmath = #arith.fastmath<fast>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
