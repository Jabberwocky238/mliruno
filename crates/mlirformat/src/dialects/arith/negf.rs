use super::*;

#[mlir::op(
    "arith.negf",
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
pub struct NegF<'a> {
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
        accept negf_accept_0 {
            input: r#"func.func @arith_negf(%arg0: f32) -> f32 {
  %n = arith.negf %arg0 : f32
  return %n: f32
}
"#,
            custom: r#"module {
  func.func @arith_negf(%arg0: f32) -> f32 {
    %0 = arith.negf %arg0 : f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "arith_negf"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.negf"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept negf_accept_1 {
            input: r#"func.func @test_negf() -> (f32) {
  %c = arith.constant 2.0 : f32
  %0 = arith.negf %c : f32
  return %0: f32
}

func.func @test_negf1(%f : f32) -> (f32) {
  %0 = arith.negf %f : f32
  %1 = arith.negf %0 : f32
  return %1: f32
}
"#,
            custom: r#"module {
  func.func @test_negf() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = arith.negf %cst : f32
    return %0 : f32
  }
  func.func @test_negf1(%arg0: f32) -> f32 {
    %0 = arith.negf %arg0 : f32
    %1 = arith.negf %0 : f32
    return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "test_negf"}> ({
    %2 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %3 = "arith.negf"(%2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "test_negf1"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.negf"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "arith.negf"(%0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept negf_accept_2 {
            input: r#"!qalias = !quant.uniform<u8:f32, 2.0:128>
func.func @qcast_no_fold_source(%arg0: tensor<4xf32>) -> tensor<4x!qalias> {
  %0 = arith.negf %arg0 : tensor<4xf32>
  %1 = quant.qcast %0 : tensor<4xf32> to tensor<4x!qalias>
  return %1 : tensor<4x!qalias>
}
"#,
            custom: r#"module {
  func.func @qcast_no_fold_source(%arg0: tensor<4xf32>) -> tensor<4x!quant.uniform<u8:f32, 2.000000e+00:128>> {
    %0 = arith.negf %arg0 : tensor<4xf32>
    %1 = quant.qcast %0 : tensor<4xf32> to tensor<4x!quant.uniform<u8:f32, 2.000000e+00:128>>
    return %1 : tensor<4x!quant.uniform<u8:f32, 2.000000e+00:128>>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4xf32>) -> tensor<4x!quant.uniform<u8:f32, 2.000000e+00:128>>, sym_name = "qcast_no_fold_source"}> ({
  ^bb0(%arg0: tensor<4xf32>):
    %0 = "arith.negf"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<4xf32>) -> tensor<4xf32>
    %1 = "quant.qcast"(%0) : (tensor<4xf32>) -> tensor<4x!quant.uniform<u8:f32, 2.000000e+00:128>>
    "func.return"(%1) : (tensor<4x!quant.uniform<u8:f32, 2.000000e+00:128>>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
