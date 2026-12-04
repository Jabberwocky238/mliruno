use super::*;

#[mlir::op(
    "math.acosh",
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
pub struct AcoshOp<'a> {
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
        accept acosh_accept_0 {
            input: r#"func.func @unranked_acosh_op(%arg: tensor<*xf32>) -> tensor<*xf32>{
  %a = math.acosh %arg : tensor<*xf32>
  return %a: tensor<*xf32>
}
"#,
            custom: r#"module {
  func.func @unranked_acosh_op(%arg0: tensor<*xf32>) -> tensor<*xf32> {
    %0 = math.acosh %arg0 : tensor<*xf32>
    return %0 : tensor<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> tensor<*xf32>, sym_name = "unranked_acosh_op"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "math.acosh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<*xf32>) -> tensor<*xf32>
    "func.return"(%0) : (tensor<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acosh_accept_1 {
            input: r#"func.func @non_static_shape_acosh_op(%arg: tensor<?xf32>) -> tensor<?xf32>{
  %a = math.acosh %arg : tensor<?xf32>
  return %a: tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @non_static_shape_acosh_op(%arg0: tensor<?xf32>) -> tensor<?xf32> {
    %0 = math.acosh %arg0 : tensor<?xf32>
    return %0 : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xf32>, sym_name = "non_static_shape_acosh_op"}> ({
  ^bb0(%arg0: tensor<?xf32>):
    %0 = "math.acosh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<?xf32>) -> tensor<?xf32>
    "func.return"(%0) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acosh_accept_2 {
            input: r#"module @test_module {
  func.func @math_acosh(%arg_f32 : f32, %arg_f64 : f64) -> (f32, f64) {
    %result32 = math.acosh %arg_f32 : f32
    %result64 = math.acosh %arg_f64 : f64
    func.return %result32, %result64 : f32, f64
  }
}
"#,
            custom: r#"module @test_module {
  func.func @math_acosh(%arg0: f32, %arg1: f64) -> (f32, f64) {
    %0 = math.acosh %arg0 : f32
    %1 = math.acosh %arg1 : f64
    return %0, %1 : f32, f64
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_module"}> ({
  "func.func"() <{function_type = (f32, f64) -> (f32, f64), sym_name = "math_acosh"}> ({
  ^bb0(%arg0: f32, %arg1: f64):
    %0 = "math.acosh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "math.acosh"(%arg1) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"(%0, %1) : (f32, f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
