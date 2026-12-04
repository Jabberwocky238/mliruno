use super::*;

#[mlir::op(
    "math.tanh",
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
pub struct TanhOp<'a> {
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
        accept tanh_accept_0 {
            input: r#"func.func @tanh(%arg: f32) -> f32 {
  %res = math.tanh %arg : f32
  return %res : f32
}
"#,
            custom: r#"module {
  func.func @tanh(%arg0: f32) -> f32 {
    %0 = math.tanh %arg0 : f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "tanh"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.tanh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tanh_accept_1 {
            input: r#"func.func @unranked_tanh_op(%arg: tensor<*xf32>) -> tensor<*xf32>{
  %a = math.tanh %arg : tensor<*xf32>
  return %a: tensor<*xf32>
}
"#,
            custom: r#"module {
  func.func @unranked_tanh_op(%arg0: tensor<*xf32>) -> tensor<*xf32> {
    %0 = math.tanh %arg0 : tensor<*xf32>
    return %0 : tensor<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> tensor<*xf32>, sym_name = "unranked_tanh_op"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "math.tanh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<*xf32>) -> tensor<*xf32>
    "func.return"(%0) : (tensor<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tanh_accept_2 {
            input: r#"func.func @vector_tanh(%arg: vector<4xf32>) -> vector<4xf32> {
  %res = math.tanh %arg : vector<4xf32>
  return %res : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @vector_tanh(%arg0: vector<4xf32>) -> vector<4xf32> {
    %0 = math.tanh %arg0 : vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "vector_tanh"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "math.tanh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
