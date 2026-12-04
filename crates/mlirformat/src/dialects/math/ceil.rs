use super::*;

#[mlir::op(
    "math.ceil",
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
pub struct CeilOp<'a> {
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
        accept ceil_accept_0 {
            input: r#"func.func @ceilf_func(%a: f64) -> f64 {
  %ret = math.ceil %a : f64
  return %ret : f64
}
"#,
            custom: r#"module {
  func.func @ceilf_func(%arg0: f64) -> f64 {
    %0 = math.ceil %arg0 : f64
    return %0 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64) -> f64, sym_name = "ceilf_func"}> ({
  ^bb0(%arg0: f64):
    %0 = "math.ceil"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"(%0) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ceil_accept_1 {
            input: r#"func.func @ceilf_fnuz_func(%a: f8E5M2FNUZ) -> f8E5M2FNUZ {
  %ret = math.ceil %a : f8E5M2FNUZ
  return %ret : f8E5M2FNUZ
}
"#,
            custom: r#"module {
  func.func @ceilf_fnuz_func(%arg0: f8E5M2FNUZ) -> f8E5M2FNUZ {
    %0 = math.ceil %arg0 : f8E5M2FNUZ
    return %0 : f8E5M2FNUZ
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f8E5M2FNUZ) -> f8E5M2FNUZ, sym_name = "ceilf_fnuz_func"}> ({
  ^bb0(%arg0: f8E5M2FNUZ):
    %0 = "math.ceil"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f8E5M2FNUZ) -> f8E5M2FNUZ
    "func.return"(%0) : (f8E5M2FNUZ) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ceil_accept_2 {
            input: r#"func.func @unranked_ceil_op(%arg: tensor<*xf32>) -> tensor<*xf32>{
  %a = math.ceil %arg : tensor<*xf32>
  return %a: tensor<*xf32>
}
"#,
            custom: r#"module {
  func.func @unranked_ceil_op(%arg0: tensor<*xf32>) -> tensor<*xf32> {
    %0 = math.ceil %arg0 : tensor<*xf32>
    return %0 : tensor<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> tensor<*xf32>, sym_name = "unranked_ceil_op"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "math.ceil"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<*xf32>) -> tensor<*xf32>
    "func.return"(%0) : (tensor<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
