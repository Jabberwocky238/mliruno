use super::*;

#[mlir::op(
    "math.sinh",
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
pub struct SinhOp<'a> {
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
        accept sinh_accept_0 {
            input: r#"func.func @unranked_sinh_op(%arg: tensor<*xf32>) -> tensor<*xf32>{
  %a = math.sinh %arg : tensor<*xf32>
  return %a: tensor<*xf32>
}
"#,
            custom: r#"module {
  func.func @unranked_sinh_op(%arg0: tensor<*xf32>) -> tensor<*xf32> {
    %0 = math.sinh %arg0 : tensor<*xf32>
    return %0 : tensor<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> tensor<*xf32>, sym_name = "unranked_sinh_op"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "math.sinh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<*xf32>) -> tensor<*xf32>
    "func.return"(%0) : (tensor<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sinh_accept_1 {
            input: r#"func.func @hyperbolics(%arg0: f32) {
  %0 = math.sinh %arg0 : f32

  %1 = math.cosh %arg0 : f32

  %2 = math.tanh %arg0 : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @hyperbolics(%arg0: f32) {
    %0 = math.sinh %arg0 : f32
    %1 = math.cosh %arg0 : f32
    %2 = math.tanh %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "hyperbolics"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.sinh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "math.cosh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %2 = "math.tanh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sinh_accept_2 {
            input: r#"func.func @non_static_shape_sinh_op(%arg: tensor<?xf32>) -> tensor<?xf32>{
  %a = math.sinh %arg : tensor<?xf32>
  return %a: tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @non_static_shape_sinh_op(%arg0: tensor<?xf32>) -> tensor<?xf32> {
    %0 = math.sinh %arg0 : tensor<?xf32>
    return %0 : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xf32>, sym_name = "non_static_shape_sinh_op"}> ({
  ^bb0(%arg0: tensor<?xf32>):
    %0 = "math.sinh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<?xf32>) -> tensor<?xf32>
    "func.return"(%0) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
