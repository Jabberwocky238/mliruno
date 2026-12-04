use super::*;

#[mlir::op(
    "math.isfinite",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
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
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ])
    ),
    matches("result type has i1 element type and same shape as operands" = With(
        "operand",
        "result",
        Xf::I1Shape
    ))
)]
pub struct IsFiniteOp<'a> {
    #[slot(ty)]
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(i1 = ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept isfinite_accept_0 {
            input: r#"func.func @isfinite_double(%arg0 : f64) {
  %0 = math.isfinite %arg0 : f64
  func.return
}
"#,
            custom: r#"module {
  func.func @isfinite_double(%arg0: f64) {
    %0 = math.isfinite %arg0 : f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64) -> (), sym_name = "isfinite_double"}> ({
  ^bb0(%arg0: f64):
    %0 = "math.isfinite"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f64) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept isfinite_accept_1 {
            input: r#"func.func @isfinite_0dvector(%arg0 : vector<f32>) {
  %0 = math.isfinite %arg0 : vector<f32>
  func.return
}
"#,
            custom: r#"module {
  func.func @isfinite_0dvector(%arg0: vector<f32>) {
    %0 = math.isfinite %arg0 : vector<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>) -> (), sym_name = "isfinite_0dvector"}> ({
  ^bb0(%arg0: vector<f32>):
    %0 = "math.isfinite"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<f32>) -> vector<i1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept isfinite_accept_2 {
            input: r#"func.func @full_example() {
  %neg14fp8 = arith.constant -1.4 : f8E4M3FN
  %abs = math.absf %neg14fp8 : f8E4M3FN

  %twof8E8M0FNU = arith.constant 2.0 : f8E8M0FNU
  %fourf8E8M0FNU = arith.constant 4.0 : f8E8M0FNU
  %eightf8E8M0FNU = arith.constant 8.0 : f8E8M0FNU
  %fma = math.fma %fourf8E8M0FNU, %twof8E8M0FNU, %eightf8E8M0FNU : f8E8M0FNU

  %isinf = math.isinf %neg14fp8 : f8E4M3FN
  %isnan = math.isnan %neg14fp8 : f8E4M3FN
  %isnormal = math.isnormal %neg14fp8 : f8E4M3FN
  %isfinite = math.isfinite %neg14fp8 : f8E4M3FN

  return
}
"#,
            custom: r#"module {
  func.func @full_example() {
    %cst = arith.constant -1.375000e+00 : f8E4M3FN
    %0 = math.absf %cst : f8E4M3FN
    %cst_0 = arith.constant 2.000000e+00 : f8E8M0FNU
    %cst_1 = arith.constant 4.000000e+00 : f8E8M0FNU
    %cst_2 = arith.constant 8.000000e+00 : f8E8M0FNU
    %1 = math.fma %cst_1, %cst_0, %cst_2 : f8E8M0FNU
    %2 = math.isinf %cst : f8E4M3FN
    %3 = math.isnan %cst : f8E4M3FN
    %4 = math.isnormal %cst : f8E4M3FN
    %5 = math.isfinite %cst : f8E4M3FN
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "full_example"}> ({
    %0 = "arith.constant"() <{value = -1.375000e+00 : f8E4M3FN}> : () -> f8E4M3FN
    %1 = "math.absf"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> f8E4M3FN
    %2 = "arith.constant"() <{value = 2.000000e+00 : f8E8M0FNU}> : () -> f8E8M0FNU
    %3 = "arith.constant"() <{value = 4.000000e+00 : f8E8M0FNU}> : () -> f8E8M0FNU
    %4 = "arith.constant"() <{value = 8.000000e+00 : f8E8M0FNU}> : () -> f8E8M0FNU
    %5 = "math.fma"(%3, %2, %4) <{fastmath = #arith.fastmath<none>}> : (f8E8M0FNU, f8E8M0FNU, f8E8M0FNU) -> f8E8M0FNU
    %6 = "math.isinf"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    %7 = "math.isnan"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    %8 = "math.isnormal"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    %9 = "math.isfinite"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
