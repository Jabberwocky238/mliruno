use super::*;

#[mlir::op(
    "math.round",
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
pub struct RoundOp<'a> {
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
        accept round_accept_0 {
            input: r#"func.func @round(%arg0 : f32) {
  %0 = math.round %arg0 : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @round(%arg0: f32) {
    %0 = math.round %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "round"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.round"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept round_accept_1 {
            input: r#"func.func @roundf_func(%a: f32) -> f32 {
  %ret = math.round %a : f32
  return %ret : f32
}
"#,
            custom: r#"module {
  func.func @roundf_func(%arg0: f32) -> f32 {
    %0 = math.round %arg0 : f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "roundf_func"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.round"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept round_accept_2 {
            input: r#"func.func @unranked_round_op(%arg: tensor<*xf32>) -> tensor<*xf32>{
  %a = math.round %arg : tensor<*xf32>
  return %a: tensor<*xf32>
}
"#,
            custom: r#"module {
  func.func @unranked_round_op(%arg0: tensor<*xf32>) -> tensor<*xf32> {
    %0 = math.round %arg0 : tensor<*xf32>
    return %0 : tensor<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> tensor<*xf32>, sym_name = "unranked_round_op"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "math.round"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<*xf32>) -> tensor<*xf32>
    "func.return"(%0) : (tensor<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
